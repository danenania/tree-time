use std::{path::PathBuf, time::Duration};

#[non_exhaustive]
#[derive(Debug, Default)]
pub struct Options {
    pub(crate) exclude: Vec<String>,
    pub(crate) include: Vec<String>,
    pub(crate) follow_symlinks: bool,
    pub(crate) max_depth: Option<usize>,
    pub(crate) threads: Option<usize>,
    pub(crate) timeout: Option<Duration>,
    pub(crate) gitignore: bool,
    pub(crate) ignore_hidden: bool,
    pub(crate) cwd: Option<PathBuf>,
}

impl Options {
    /// Include only paths matching the given glob patterns
    pub fn include<I, S>(mut self, items: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.include.extend(items.into_iter().map(Into::into));
        self
    }

    /// Exclude paths matching the given glob patterns
    pub fn exclude<I, S>(mut self, items: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        self.exclude.extend(items.into_iter().map(Into::into));
        self
    }

    /// Whether to follow symlinks
    pub fn follow_symlinks(mut self, v: bool) -> Self {
        self.follow_symlinks = v;
        self
    }

    /// Maximum depth of subdirectories to traverse
    pub fn max_depth(mut self, v: Option<usize>) -> Self {
        self.max_depth = v;
        self
    }

    /// Number of worker threads (automatic if omitted)
    pub fn threads(mut self, v: Option<usize>) -> Self {
        self.threads = v;
        self
    }

    /// Return timeout error if timeout is reached before all file mtimes are checked
    pub fn timeout(mut self, v: Option<Duration>) -> Self {
        self.timeout = v;
        self
    }

    /// Exclude paths based on .gitignore file if present
    pub fn gitignore(mut self, v: bool) -> Self {
        self.gitignore = v;
        self
    }

    /// Ignore hidden files (like dotfiles)
    pub fn ignore_hidden(mut self, v: bool) -> Self {
        self.ignore_hidden = v;
        self
    }

    /// Current working directory to use with relative paths
    pub fn cwd<P>(mut self, v: P) -> Self
    where
        P: Into<PathBuf>,
    {
        self.cwd = Some(v.into());
        self
    }
}
