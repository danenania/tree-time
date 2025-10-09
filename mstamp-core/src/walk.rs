use crate::errors::{Error, GlobSource};
use crate::helpers::{PathInfo, get_path_info};
use crate::options::Options;
use ignore::{DirEntry, WalkBuilder, WalkState, overrides::OverrideBuilder};
use std::{
    collections::{HashMap, HashSet},
    fs::{self, Metadata},
    path::{Path, PathBuf},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Instant,
};

pub(crate) fn walk_paths<I, P>(
    paths: I,
    opts: &Options,
    processor: impl Fn(&DirEntry, &Path, &Metadata) -> WalkState + Send + Sync + 'static,
) -> Result<(), Error>
where
    I: IntoIterator<Item = P>,
    P: AsRef<Path>,
{
    let paths: Vec<P> = paths.into_iter().collect();

    if paths.is_empty() {
        return Err(Error::InvalidParams {
            message: "at least one path or glob is required".to_string(),
        });
    }

    let deadline = opts.timeout.map(|t| Instant::now() + t);
    let follow_symlinks = opts.follow_symlinks;

    let visited_any = Arc::new(AtomicBool::new(false));
    let timed_out = Arc::new(AtomicBool::new(false));
    let processor = Arc::new(processor);

    let path_infos: Vec<PathInfo> = paths.iter().map(get_path_info).collect();

    let cwd: PathBuf = opts.cwd.clone().unwrap_or_else(|| {
        std::env::current_dir().unwrap_or_else(|err| {
            tracing::warn!(?err, "could not get cwd from env—using '.'");
            PathBuf::from(".")
        })
    });

    let any_globs = path_infos.iter().any(|pi| pi.glob.is_some());
    let has_filter_patterns = opts.exclude.len() > 0 || opts.include.len() > 0;
    let needs_groups = any_globs || has_filter_patterns;
    let mut has_group_with_abs = false;

    // only needed if we have include/exclude patterns
    let mut abs_roots: Option<HashSet<PathBuf>> = has_filter_patterns.then(HashSet::new);

    let mut glob_roots: Option<HashSet<PathBuf>> = any_globs.then(HashSet::new);

    let mut groups: Vec<Vec<PathBuf>> = if needs_groups {
        path_infos
            .iter()
            .fold(HashMap::<PathBuf, Vec<PathBuf>>::new(), |mut acc, pi| {
                let root = pi.root.clone();
                if pi.glob.is_some() {
                    if let Some(set) = glob_roots.as_mut() {
                        set.insert(root.clone());
                    }
                }
                let key = if root.is_absolute() {
                    has_group_with_abs = true;
                    if let Some(set) = abs_roots.as_mut() {
                        set.insert(root.clone());
                    }
                    root.clone()
                } else {
                    PathBuf::from("relative")
                };

                acc.entry(key).or_default().push(root);
                acc
            })
            .into_values()
            .collect()
    } else {
        let mut v = Vec::<Vec<PathBuf>>::new();
        v.push(path_infos.iter().map(|pi| pi.root.clone()).collect());
        v
    };

    for group in groups.iter_mut() {
        // sort and dedup (since dedup only removes consecutive matches) to clean up any duplicate roots
        group.sort();
        group.dedup();
    }

    // include/exclude filters should be skipped under relative roots if there are any absolute roots *and* a filter pattern is both absolute and prefixed by one of the absolute roots
    let may_skip_filters = has_filter_patterns && has_group_with_abs;
    let mut skip_filters_for_relative: Option<HashSet<String>> =
        may_skip_filters.then(HashSet::new);

    if let Some(set) = skip_filters_for_relative.as_mut() {
        if let Some(abs_roots) = &abs_roots {
            if abs_roots.len() > 0 {
                for glob in &opts.include {
                    let p = Path::new(glob);
                    if !p.is_absolute() {
                        continue;
                    }
                    for abs_root in abs_roots {
                        if p.starts_with(abs_root) {
                            set.insert(glob.to_string());
                        }
                    }
                }

                for glob in &opts.exclude {
                    let p = Path::new(glob);
                    if !p.is_absolute() {
                        continue;
                    }
                    for abs_root in abs_roots {
                        if p.starts_with(abs_root) {
                            set.insert(glob.to_string());
                        }
                    }
                }
            }
        }
    }

    for roots in groups {
        // whether we're filtering with explicit includes or glob patterns
        let mut has_allowlist = false;
        if !opts.include.is_empty() {
            has_allowlist = true;
        }
        if let Some(glob_roots) = &glob_roots {
            if roots.iter().any(|root| glob_roots.contains(root)) {
                has_allowlist = true;
            }
        }

        let (head, tail) = roots.split_first().ok_or_else(|| Error::InvalidParams {
            message: "at least one path or glob is required".into(),
        })?;

        let is_abs = head.is_absolute();

        let base = if is_abs { head } else { &cwd };

        let mut ob = OverrideBuilder::new(base);

        for pi in &path_infos {
            if let Some(glob) = &pi.glob {
                if is_abs && &pi.root != head {
                    continue;
                } else if !is_abs && pi.root.is_absolute() {
                    continue;
                }

                let mut pat = glob.to_string();

                if is_abs {
                    // for absolute globs, we only want the pattern portion
                    if let Ok(stripped) = Path::new(&glob).strip_prefix(&pi.root) {
                        pat = stripped.to_string_lossy().to_string();
                    }
                }

                // normalize for Windows-style paths
                pat = pat.replace('\\', "/");

                ob.add(&pat).map_err(|err| Error::InvalidGlob {
                    which: GlobSource::Paths,
                    pattern: pat,
                    message: err.to_string(),
                    source: Some(Box::new(err)),
                })?;
            }
        }

        let mut add_filter = |glob: &String, source: GlobSource| -> Result<(), Error> {
            let mut pat = glob.to_string();
            let glob_is_abs = Path::new(glob).is_absolute();

            // if it's an absolute path and the glob is also absolute...
            if is_abs && glob_is_abs {
                // if the glob starts with the absolute path, chop off the root and use just the glob portion of the pattern
                // if glob doesn't start with the absolute path, skip it
                if Path::new(glob).starts_with(head) {
                    if let Ok(stripped) = Path::new(&glob).strip_prefix(head) {
                        pat = stripped.to_string_lossy().to_string();
                    }
                } else {
                    return Ok(());
                }
            // if it's a relative path and the glob is is absolute...
            } else if !is_abs && glob_is_abs {
                // if there are any *other* absolute paths and one of them is a prefix for the pattern, skip it
                if let Some(skip_filters_for_relative) = &skip_filters_for_relative {
                    if skip_filters_for_relative.contains(glob) {
                        return Ok(());
                    }
                }
            }

            // normalize for Windows-style paths
            pat = pat.replace('\\', "/");

            let add_pat = match source {
                GlobSource::Exclude => format!("!{}", pat),
                _ => pat,
            };

            ob.add(&add_pat).map_err(|err| Error::InvalidGlob {
                which: source,
                pattern: glob.clone(),
                message: err.to_string(),
                source: Some(Box::new(err)),
            })?;

            Ok(())
        };

        for glob in &opts.include {
            add_filter(glob, GlobSource::Include)?;
        }

        for glob in &opts.exclude {
            add_filter(glob, GlobSource::Exclude)?;
        }

        let overrides = ob.build().map_err(|err| Error::CompileFilters {
            message: err.to_string(),
            source: Some(Box::new(err)),
        })?;

        let mut walker = if is_abs {
            WalkBuilder::new(head)
        } else {
            // for relative paths, join with cwd to make opts.cwd work correctly
            WalkBuilder::new(cwd.join(head))
        };
        for path in tail {
            if is_abs {
                walker.add(path);
            } else {
                // for relative paths, join with cwd to make opts.cwd work correctly
                walker.add(cwd.join(path));
            }
        }
        walker
            .git_ignore(opts.gitignore)
            .git_exclude(opts.gitignore)
            .git_global(opts.gitignore)
            .require_git(true) // only consider gitignore settings in git repos
            .ignore(false)
            .hidden(opts.ignore_hidden)
            .follow_links(opts.follow_symlinks)
            .max_depth(opts.max_depth)
            .overrides(overrides.clone());

        if let Some(t) = opts.threads {
            walker.threads(t);
        }

        let overrides = Arc::new(overrides);

        walker.build_parallel().run(|| {
            // get per-thread refs
            let deadline = deadline;
            let follow_symlinks = follow_symlinks;
            let has_allowlist = has_allowlist;
            let processor = Arc::clone(&processor);
            let visited_any = Arc::clone(&visited_any);
            let timed_out = Arc::clone(&timed_out);
            let overrides = Arc::clone(&overrides);

            Box::new(move |res| { // move ensures worker closure owns atomics
                match res {
                    Ok(entry) => {
                        if let Some(deadline) = deadline {
                            if Instant::now() >= deadline {
                                timed_out.store(true, Ordering::Relaxed);
                                return WalkState::Quit;
                            }
                        }

                        let path = entry.path();
                        let ft = entry.file_type();
                        let is_dir = ft.map_or(false, |ft| ft.is_dir());

                        // ensure overrides match
                        // this is needed because in some cases we will traverse directories to drill into matched paths, but we don't actually want to use the mtime of the ancestor dirs or mark them as 'visited'
                        let m = overrides.matched(path, is_dir);
                        let should_count = if has_allowlist {
                            m.is_whitelist()
                        } else {
                            !m.is_ignore() // None = allowed, Ignore = excluded
                        };

                        if !should_count {
                            return WalkState::Continue;
                        }

                        visited_any.store(true, Ordering::Relaxed);

                        let mut cached_symlink_meta: Option<Metadata> = None;

                        let is_link = ft.map_or_else(
                            || {
                                fs::symlink_metadata(path).map_or(false,|m| {
                                    let sl = m.file_type().is_symlink();
                                    if sl { cached_symlink_meta = Some(m); }
                                    sl
                                })
                            },
                            |ft| ft.is_symlink(),
                        );

                        let meta = if is_link && !follow_symlinks {
                            cached_symlink_meta.or_else(|| fs::symlink_metadata(path)
                                    .inspect_err(|err| tracing::warn!(path=%path.display(), error=?err, "skipping: failed to get symlink metadata")).ok())
                        } else {
                            entry.metadata().inspect_err(|err|
                                tracing::warn!(?err, path=%path.display(), "skipping: failed to get metadata")).ok()
                        };

                        let Some(meta) = meta else {
                            return WalkState::Continue;
                        };

                        processor(&entry, &path, &meta)
                    }
                    Err(err) => {
                        tracing::warn!(error=?err, "skipping path due to error");
                        WalkState::Continue
                    }
                }
            })
        });

        // if we timed out in the walker, bail immediately (no more groups)
        if timed_out.load(Ordering::Relaxed) {
            return Err(Error::Timeout);
        }
    }

    if !visited_any.load(Ordering::Relaxed) {
        return Err(Error::NoneChecked);
    }

    Ok(())
}
