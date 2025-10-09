use std::path::{Path, PathBuf};

pub(crate) struct PathInfo {
    pub(crate) root: PathBuf,
    pub(crate) glob: Option<String>,
}

// git-ignore style globs (no {} expansion)
const GLOB_META_CHARS: &[char] = &['*', '?', '[', ']'];
pub(crate) fn get_path_info<P: AsRef<Path>>(glob_or_path: P) -> PathInfo {
    let glob_or_path = glob_or_path.as_ref();
    if let Some(s) = glob_or_path.to_str() {
        if let Some(i) = s.find(GLOB_META_CHARS) {
            return PathInfo {
                root: PathBuf::from(s[..i].to_string()),
                glob: Some(s.to_string()),
            };
        };
    };

    PathInfo {
        root: PathBuf::from(glob_or_path),
        glob: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn get_path_info_splits_glob_root() {
        let pi = get_path_info(PathBuf::from("foo/**/*.rs"));
        assert_eq!(pi.root, PathBuf::from("foo/"));
        assert_eq!(pi.glob.as_deref(), Some("foo/**/*.rs"));
    }

    #[test]
    fn get_path_info_handles_non_globs() {
        let pi = get_path_info(PathBuf::from("foo/bar/file.rs"));
        assert_eq!(pi.root, PathBuf::from("foo/bar/file.rs"));
        assert_eq!(pi.glob.as_deref(), None);
    }
}
