use filetime::{FileTime, set_file_mtime, set_symlink_file_times};
use mstamp_core::{Error, Options, latest_mtime};
use std::{
    fs,
    path::PathBuf,
    time::{Duration, UNIX_EPOCH},
};
use tempfile::TempDir;

// Using far-future timestamps below so the actual temp dir timestamps don't interfere with logic

#[test]
fn finds_latest_mtime_in_dir() {
    let tmp = TempDir::new().unwrap();

    let a = tmp.path().join("a.txt");
    let b = tmp.path().join("b.txt");

    fs::write(&a, "a").unwrap();
    fs::write(&b, "b").unwrap();

    // set controlled mtimes
    let t1 = FileTime::from_unix_time(5_700_000_000, 0);
    let t2 = FileTime::from_unix_time(5_800_000_000, 0);
    set_file_mtime(&a, t1).unwrap();
    set_file_mtime(&b, t2).unwrap();

    let opts = Options::default();
    let latest = latest_mtime([tmp.path()], &opts).unwrap();

    let expected = UNIX_EPOCH + Duration::from_secs(5_800_000_000);
    assert_eq!(latest, expected);
}

#[test]
fn empty_input_is_error() {
    let opts = Options::default();
    let empty: [&str; 0] = [];
    let err = latest_mtime(empty, &opts).unwrap_err();

    assert!(matches!(err, Error::InvalidParams { .. }));
}

#[test]
fn finds_latest_mtime_in_multiple_dirs() {
    let tmp1 = TempDir::new().unwrap();
    let tmp2 = TempDir::new().unwrap();

    let a = tmp1.path().join("a.txt");
    let b = tmp1.path().join("b.txt");

    let c = tmp2.path().join("c.txt");
    let d = tmp2.path().join("d.txt");

    fs::write(&a, "a").unwrap();
    fs::write(&b, "b").unwrap();
    fs::write(&c, "c").unwrap();
    fs::write(&d, "d").unwrap();

    // set controlled mtimes
    let t1 = FileTime::from_unix_time(5_700_000_000, 0);
    let t2 = FileTime::from_unix_time(5_800_000_000, 0);
    let t3 = FileTime::from_unix_time(5_900_000_000, 0);
    let t4 = FileTime::from_unix_time(6_000_000_000, 0);
    set_file_mtime(&a, t1).unwrap();
    set_file_mtime(&b, t2).unwrap();
    set_file_mtime(&c, t3).unwrap();
    set_file_mtime(&d, t4).unwrap();

    let opts = Options::default();
    let latest = latest_mtime([tmp1.path(), tmp2.path()], &opts).unwrap();

    let expected = UNIX_EPOCH + Duration::from_secs(6_000_000_000);
    assert_eq!(latest, expected);
}

#[test]
fn finds_latest_mtime_in_multiple_dirs_and_files() {
    let tmp1 = TempDir::new().unwrap();
    let tmp2 = TempDir::new().unwrap();
    let tmp3 = TempDir::new().unwrap();

    let a = tmp1.path().join("a.txt");
    let b = tmp1.path().join("b.txt");

    let c = tmp2.path().join("c.txt");
    let d = tmp2.path().join("d.txt");

    let e = tmp3.path().join("e.txt");

    fs::write(&a, "a").unwrap();
    fs::write(&b, "b").unwrap();
    fs::write(&c, "c").unwrap();
    fs::write(&d, "d").unwrap();
    fs::write(&e, "e").unwrap();

    // set controlled mtimes
    let t1 = FileTime::from_unix_time(5_700_000_000, 0);
    let t2 = FileTime::from_unix_time(5_800_000_000, 0);
    let t3 = FileTime::from_unix_time(5_900_000_000, 0);
    let t4 = FileTime::from_unix_time(6_000_000_000, 0);
    let t5 = FileTime::from_unix_time(6_100_000_000, 0);

    set_file_mtime(&a, t1).unwrap();
    set_file_mtime(&b, t2).unwrap();
    set_file_mtime(&c, t3).unwrap();
    set_file_mtime(&d, t4).unwrap();
    set_file_mtime(&e, t5).unwrap();

    let fp = tmp3.path().join("e.txt");

    let opts = Options::default();
    let latest = latest_mtime([tmp1.path(), tmp2.path(), &fp], &opts).unwrap();

    let expected = UNIX_EPOCH + Duration::from_secs(6_100_000_000);
    assert_eq!(latest, expected);
}

#[test]
fn finds_latest_mtime_in_glob_pattern() {
    let tmp = TempDir::new().unwrap();

    let dir1 = tmp.path().join("test1");
    let dir2 = tmp.path().join("test2");

    let a = dir1.join("a.txt");
    let b = dir2.join("b.txt");

    fs::create_dir_all(dir1).unwrap();
    fs::create_dir_all(dir2).unwrap();
    fs::write(&a, "a").unwrap();
    fs::write(&b, "b").unwrap();

    // set controlled mtimes
    let t1 = FileTime::from_unix_time(5_700_000_000, 0);
    let t2 = FileTime::from_unix_time(5_800_000_000, 0);
    set_file_mtime(&a, t1).unwrap();
    set_file_mtime(&b, t2).unwrap();

    let opts = Options::default();
    let latest = latest_mtime([tmp.path().join("**/*.txt")], &opts).unwrap();

    let expected = UNIX_EPOCH + Duration::from_secs(5_800_000_000);
    assert_eq!(latest, expected);
}

#[test]
fn exclude_pattern_filters_files() {
    let tmp = TempDir::new().unwrap();

    let a = tmp.path().join("keep.txt");
    let b = tmp.path().join("skip.log");

    fs::write(&a, "a").unwrap();
    fs::write(&b, "b").unwrap();

    let t1 = FileTime::from_unix_time(5_700_000_000, 0);
    let t2 = FileTime::from_unix_time(5_800_000_000, 0);
    set_file_mtime(&a, t1).unwrap();
    set_file_mtime(&b, t2).unwrap();

    let opts = Options::default().exclude(["*.log"]);
    let latest = latest_mtime([tmp.path()], &opts).unwrap();

    // Should only find keep.txt since skip.log is excluded
    let expected = UNIX_EPOCH + Duration::from_secs(5_700_000_000);
    assert_eq!(latest, expected);
}

#[test]
fn include_pattern_filters_files() {
    let tmp = TempDir::new().unwrap();

    let a = tmp.path().join("file.txt");
    let b = tmp.path().join("file.rs");
    let c = tmp.path().join("file.md");

    fs::write(&a, "a").unwrap();
    fs::write(&b, "b").unwrap();
    fs::write(&c, "c").unwrap();

    let t1 = FileTime::from_unix_time(5_700_000_000, 0);
    let t2 = FileTime::from_unix_time(5_800_000_000, 0);
    let t3 = FileTime::from_unix_time(5_900_000_000, 0);
    set_file_mtime(&a, t1).unwrap();
    set_file_mtime(&b, t2).unwrap();
    set_file_mtime(&c, t3).unwrap();

    let opts = Options::default().include(["*.rs"]);
    let latest = latest_mtime([tmp.path()], &opts).unwrap();

    // Should only find file.rs
    let expected = UNIX_EPOCH + Duration::from_secs(5_800_000_000);
    assert_eq!(latest, expected);
}

#[test]
fn include_and_exclude_work_together() {
    let tmp = TempDir::new().unwrap();

    let a = tmp.path().join("test.rs");
    let b = tmp.path().join("test.txt");
    let c = tmp.path().join("skip.rs");

    fs::write(&a, "a").unwrap();
    fs::write(&b, "b").unwrap();
    fs::write(&c, "c").unwrap();

    let t1 = FileTime::from_unix_time(5_700_000_000, 0);
    let t2 = FileTime::from_unix_time(5_800_000_000, 0);
    let t3 = FileTime::from_unix_time(5_900_000_000, 0);
    set_file_mtime(&a, t1).unwrap();
    set_file_mtime(&b, t2).unwrap();
    set_file_mtime(&c, t3).unwrap();

    let opts = Options::default().include(["*.rs"]).exclude(["skip.*"]);
    let latest = latest_mtime([tmp.path()], &opts).unwrap();

    // Should only find test.rs (included .rs, but excluded skip.*)
    let expected = UNIX_EPOCH + Duration::from_secs(5_700_000_000);
    assert_eq!(latest, expected);
}

#[test]
fn max_depth_limits_traversal() {
    let tmp = TempDir::new().unwrap();

    let a = tmp.path().join("file.txt");
    let dir1 = tmp.path().join("level1");
    let b = dir1.join("file.txt");
    let dir2 = dir1.join("level2");
    let c = dir2.join("file.txt");

    fs::write(&a, "a").unwrap();
    fs::create_dir_all(&dir2).unwrap();
    fs::write(&b, "b").unwrap();
    fs::write(&c, "c").unwrap();

    let t1 = FileTime::from_unix_time(5_700_000_000, 0);
    let t2 = FileTime::from_unix_time(5_800_000_000, 0);
    let t3 = FileTime::from_unix_time(5_900_000_000, 0);
    set_file_mtime(&a, t1).unwrap();
    set_file_mtime(&b, t2).unwrap();
    set_file_mtime(&c, t3).unwrap();

    // looking into the root dir is already depth 1 (0 would only look at the mtimes of top-level dirs, no children)
    let opts = Options::default().max_depth(Some(2));
    let latest = latest_mtime([tmp.path()], &opts).unwrap();

    // Should find a and b, but not c (depth 3)
    let expected = UNIX_EPOCH + Duration::from_secs(5_800_000_000);
    assert_eq!(latest, expected);
}

#[test]
fn max_depth_applies_when_using_glob_roots() {
    let tmp = TempDir::new().unwrap();

    let a = tmp.path().join("a.txt"); // depth 1
    let l1 = tmp.path().join("l1");
    let b = l1.join("b.txt"); // depth 2
    let l2 = l1.join("l2");
    let c = l2.join("c.txt"); // depth 3

    fs::create_dir_all(&l2).unwrap();
    fs::write(&a, "a").unwrap();
    fs::write(&b, "b").unwrap();
    fs::write(&c, "c").unwrap();

    set_file_mtime(&a, FileTime::from_unix_time(5_700_000_000, 0)).unwrap();
    set_file_mtime(&b, FileTime::from_unix_time(5_900_000_000, 0)).unwrap(); // should win at depth<=2
    set_file_mtime(&c, FileTime::from_unix_time(6_100_000_000, 0)).unwrap();

    // Root passed as glob; max_depth 2 should consider a & b but not c
    let latest = latest_mtime(
        [tmp.path().join("**/*.txt")],
        &Options::default().max_depth(Some(2)),
    )
    .unwrap();
    assert_eq!(latest, UNIX_EPOCH + Duration::from_secs(5_900_000_000));
}

#[test]
fn ignore_hidden_skips_dotfiles() {
    let tmp = TempDir::new().unwrap();

    let a = tmp.path().join("visible.txt");
    let b = tmp.path().join(".hidden.txt");

    fs::write(&a, "a").unwrap();
    fs::write(&b, "b").unwrap();

    let t1 = FileTime::from_unix_time(5_700_000_000, 0);
    let t2 = FileTime::from_unix_time(5_800_000_000, 0);
    set_file_mtime(&a, t1).unwrap();
    set_file_mtime(&b, t2).unwrap();

    let opts = Options::default().ignore_hidden(true);
    let latest = latest_mtime([tmp.path()], &opts).unwrap();

    // Should only find visible.txt
    let expected = UNIX_EPOCH + Duration::from_secs(5_700_000_000);
    assert_eq!(latest, expected);
}

#[test]
fn ignore_hidden_false_includes_dotfiles() {
    let tmp = TempDir::new().unwrap();

    let a = tmp.path().join("visible.txt");
    let b = tmp.path().join(".hidden.txt");

    fs::write(&a, "a").unwrap();
    fs::write(&b, "b").unwrap();

    let t1 = FileTime::from_unix_time(5_700_000_000, 0);
    let t2 = FileTime::from_unix_time(5_800_000_000, 0);
    set_file_mtime(&a, t1).unwrap();
    set_file_mtime(&b, t2).unwrap();

    let opts = Options::default().ignore_hidden(false);
    let latest = latest_mtime([tmp.path()], &opts).unwrap();

    // Should find both files
    let expected = UNIX_EPOCH + Duration::from_secs(5_800_000_000);
    assert_eq!(latest, expected);
}

#[test]
fn hidden_directory_respected_when_ignore_hidden_true() {
    let tmp = TempDir::new().unwrap();

    let hidden_dir = tmp.path().join(".cache");
    let visible = tmp.path().join("visible.txt");
    fs::create_dir(&hidden_dir).unwrap();

    let hidden_file = hidden_dir.join("x.txt");
    fs::write(&hidden_file, "h").unwrap();
    fs::write(&visible, "v").unwrap();

    // Make hidden file newer; it should be skipped when ignore_hidden(true)
    set_file_mtime(&hidden_file, FileTime::from_unix_time(6_000_000_000, 0)).unwrap();
    set_file_mtime(&visible, FileTime::from_unix_time(5_800_000_000, 0)).unwrap();

    let latest = latest_mtime([tmp.path()], &Options::default().ignore_hidden(true)).unwrap();
    assert_eq!(latest, UNIX_EPOCH + Duration::from_secs(5_800_000_000));

    // With ignore_hidden(false), hidden file should be considered and win
    let latest = latest_mtime([tmp.path()], &Options::default().ignore_hidden(false)).unwrap();
    assert_eq!(latest, UNIX_EPOCH + Duration::from_secs(6_000_000_000));
}

#[test]
fn timeout_error_when_exceeded() {
    let tmp = TempDir::new().unwrap();

    // Create many files to make the walk take time
    for i in 0..100 {
        let file = tmp.path().join(format!("file{}.txt", i));
        fs::write(&file, "content").unwrap();
    }

    // Very short timeout should cause error
    let opts = Options::default().timeout(Some(Duration::from_nanos(1)));
    let result = latest_mtime([tmp.path()], &opts);

    assert!(matches!(result, Err(Error::Timeout)));
}

#[test]
fn follow_symlinks_traverses_links() {
    let tmp = TempDir::new().unwrap();

    let real_dir = tmp.path().join("real");
    let link_dir = tmp.path().join("link");
    let real_file = real_dir.join("file.txt");

    fs::create_dir(&real_dir).unwrap();
    fs::write(&real_file, "content").unwrap();

    #[cfg(unix)]
    std::os::unix::fs::symlink(&real_dir, &link_dir).unwrap();

    #[cfg(windows)]
    std::os::windows::fs::symlink_dir(&real_dir, &link_dir).unwrap();

    let t = FileTime::from_unix_time(5_800_000_000, 0);
    set_file_mtime(&real_file, t).unwrap();

    let opts = Options::default().follow_symlinks(true);
    let latest = latest_mtime([&link_dir], &opts).unwrap();

    // Should find the file through the symlink
    let expected = UNIX_EPOCH + Duration::from_secs(5_800_000_000);
    assert_eq!(latest, expected);
}

#[test]
fn symlink_mtime_not_followed_when_follow_symlinks_false() {
    let tmp = TempDir::new().unwrap();

    let real_file = tmp.path().join("real.txt");
    let link_file = tmp.path().join("link.txt");

    fs::write(&real_file, "content").unwrap();

    #[cfg(unix)]
    std::os::unix::fs::symlink(&real_file, &link_file).unwrap();

    #[cfg(windows)]
    std::os::windows::fs::symlink_file(&real_file, &link_file).unwrap();

    // Set different mtimes for the real file and the symlink itself
    let real_time = FileTime::from_unix_time(5_700_000_000, 0);
    let link_time = FileTime::from_unix_time(5_800_000_000, 0);

    set_file_mtime(&real_file, real_time).unwrap();
    // Set symlink's own mtime (not the target's)
    set_symlink_file_times(&link_file, link_time, link_time).unwrap();

    let opts = Options::default().follow_symlinks(false);
    let latest = latest_mtime([tmp.path()], &opts).unwrap();

    // Should use the symlink's own mtime (5_800_000_000), not the target's
    let expected = UNIX_EPOCH + Duration::from_secs(5_800_000_000);
    assert_eq!(latest, expected);
}

#[test]
fn cwd_option_affects_relative_paths() {
    let tmp = TempDir::new().unwrap();
    let subdir = tmp.path().join("subdir");
    let file = subdir.join("file.txt");

    fs::create_dir(&subdir).unwrap();
    fs::write(&file, "content").unwrap();

    let t = FileTime::from_unix_time(5_800_000_000, 0);
    set_file_mtime(&file, t).unwrap();

    // Use relative path with cwd set to tmp
    let opts = Options::default().cwd(tmp.path());
    let latest = latest_mtime(["subdir"], &opts).unwrap();

    let expected = UNIX_EPOCH + Duration::from_secs(5_800_000_000);
    assert_eq!(latest, expected);
}

#[test]
fn threads_option_works() {
    let tmp = TempDir::new().unwrap();

    for i in 0..10 {
        let file = tmp.path().join(format!("file{}.txt", i));
        fs::write(&file, "content").unwrap();
    }

    let t = FileTime::from_unix_time(5_800_000_000, 0);
    for i in 0..10 {
        let file = tmp.path().join(format!("file{}.txt", i));
        set_file_mtime(&file, t).unwrap();
    }

    // Test with explicit thread count
    let opts = Options::default().threads(Some(2));
    let latest = latest_mtime([tmp.path()], &opts).unwrap();

    let expected = UNIX_EPOCH + Duration::from_secs(5_800_000_000);
    assert_eq!(latest, expected);
}

#[test]
fn multiple_include_patterns() {
    let tmp = TempDir::new().unwrap();

    let a = tmp.path().join("test.rs");
    let b = tmp.path().join("test.md");
    let c = tmp.path().join("test.txt");

    fs::write(&a, "a").unwrap();
    fs::write(&b, "b").unwrap();
    fs::write(&c, "c").unwrap();

    let t1 = FileTime::from_unix_time(5_700_000_000, 0);
    let t2 = FileTime::from_unix_time(5_800_000_000, 0);
    let t3 = FileTime::from_unix_time(5_900_000_000, 0);
    set_file_mtime(&a, t1).unwrap();
    set_file_mtime(&b, t2).unwrap();
    set_file_mtime(&c, t3).unwrap();

    let opts = Options::default().include(["*.rs", "*.md"]);
    let latest = latest_mtime([tmp.path()], &opts).unwrap();

    // Should find .rs and .md but not .txt
    let expected = UNIX_EPOCH + Duration::from_secs(5_800_000_000);
    assert_eq!(latest, expected);
}

#[test]
fn multiple_exclude_patterns() {
    let tmp = TempDir::new().unwrap();

    let a = tmp.path().join("keep.txt");
    let b = tmp.path().join("skip.log");
    let c = tmp.path().join("skip.tmp");

    fs::write(&a, "a").unwrap();
    fs::write(&b, "b").unwrap();
    fs::write(&c, "c").unwrap();

    let t1 = FileTime::from_unix_time(5_700_000_000, 0);
    let t2 = FileTime::from_unix_time(5_800_000_000, 0);
    let t3 = FileTime::from_unix_time(5_900_000_000, 0);
    set_file_mtime(&a, t1).unwrap();
    set_file_mtime(&b, t2).unwrap();
    set_file_mtime(&c, t3).unwrap();

    let opts = Options::default().exclude(["*.log", "*.tmp"]);
    let latest = latest_mtime([tmp.path()], &opts).unwrap();

    // Should only find keep.txt
    let expected = UNIX_EPOCH + Duration::from_secs(5_700_000_000);
    assert_eq!(latest, expected);
}

#[test]
fn absolute_exclude_applies_to_matching_absolute_path() {
    let tmp = TempDir::new().unwrap();

    let a = tmp.path().join("keep.txt");
    let b = tmp.path().join("skip.log");

    fs::write(&a, "a").unwrap();
    fs::write(&b, "b").unwrap();

    let t1 = FileTime::from_unix_time(5_700_000_000, 0);
    let t2 = FileTime::from_unix_time(5_800_000_000, 0);
    set_file_mtime(&a, t1).unwrap();
    set_file_mtime(&b, t2).unwrap();

    // Absolute path with absolute exclude pattern that matches it
    let abs_exclude = tmp.path().join("*.log").to_string_lossy().to_string();
    let opts = Options::default().exclude([abs_exclude]);
    let latest = latest_mtime([tmp.path()], &opts).unwrap();

    // Should only find keep.txt
    let expected = UNIX_EPOCH + Duration::from_secs(5_700_000_000);
    assert_eq!(latest, expected);
}

#[test]
fn relative_exclude_applies_to_relative_path() {
    let tmp = TempDir::new().unwrap();
    let subdir = tmp.path().join("subdir");

    fs::create_dir(&subdir).unwrap();

    let a = subdir.join("keep.txt");
    let b = subdir.join("skip.log");

    fs::write(&a, "a").unwrap();
    fs::write(&b, "b").unwrap();

    let t1 = FileTime::from_unix_time(5_700_000_000, 0);
    let t2 = FileTime::from_unix_time(5_800_000_000, 0);
    set_file_mtime(&a, t1).unwrap();
    set_file_mtime(&b, t2).unwrap();

    // Relative path with relative exclude pattern
    let opts = Options::default().cwd(tmp.path()).exclude(["*.log"]);
    let latest = latest_mtime(["subdir"], &opts).unwrap();

    // Should only find keep.txt
    let expected = UNIX_EPOCH + Duration::from_secs(5_700_000_000);
    assert_eq!(latest, expected);
}

#[test]
fn mixed_absolute_and_relative_paths_with_selective_filters() {
    let tmp1 = TempDir::new().unwrap();
    let tmp2 = TempDir::new().unwrap();
    let subdir = tmp2.path().join("subdir");

    fs::create_dir(&subdir).unwrap();

    // Files in absolute path tmp1
    let a = tmp1.path().join("file.txt");
    let b = tmp1.path().join("file.log");

    // Files in relative path subdir (relative to tmp2)
    let c = subdir.join("file.txt");
    let d = subdir.join("file.log");

    fs::write(&a, "a").unwrap();
    fs::write(&b, "b").unwrap();
    fs::write(&c, "c").unwrap();
    fs::write(&d, "d").unwrap();

    let t1 = FileTime::from_unix_time(5_700_000_000, 0);
    let t2 = FileTime::from_unix_time(5_800_000_000, 0);
    let t3 = FileTime::from_unix_time(5_900_000_000, 0);
    let t4 = FileTime::from_unix_time(6_000_000_000, 0);
    set_file_mtime(&a, t1).unwrap();
    set_file_mtime(&b, t2).unwrap();
    set_file_mtime(&c, t3).unwrap();
    set_file_mtime(&d, t4).unwrap();

    // Absolute exclude that matches tmp1 - should only apply to absolute group
    let abs_exclude = tmp1.path().join("*.log").to_string_lossy().to_string();

    let opts = Options::default().cwd(tmp2.path()).exclude([abs_exclude]);

    let latest = latest_mtime([tmp1.path(), &PathBuf::from("subdir")], &opts).unwrap();

    // Should find:
    // - a (5_700_000_000) from absolute path (b is excluded by absolute filter)
    // - c (5_900_000_000) from relative path
    // - d (6_000_000_000) from relative path (absolute filter doesn't apply here)
    let expected = UNIX_EPOCH + Duration::from_secs(6_000_000_000);
    assert_eq!(latest, expected);
}

#[test]
fn anchored_include_is_base_anchored_under_cwd() {
    let tmp = TempDir::new().unwrap();
    let base = tmp.path();

    let a = base.join("A/keep.txt");
    let b = base.join("B/keep.txt");
    fs::create_dir_all(a.parent().unwrap()).unwrap();
    fs::create_dir_all(b.parent().unwrap()).unwrap();
    fs::write(&a, "a").unwrap();
    fs::write(&b, "b").unwrap();

    set_file_mtime(&a, FileTime::from_unix_time(5_800_000_000, 0)).unwrap();
    set_file_mtime(&b, FileTime::from_unix_time(6_000_000_000, 0)).unwrap();

    let opts = Options::default().cwd(base).include(["/**/keep.txt"]);
    let latest = latest_mtime(["A", "B"], &opts).unwrap();
    assert_eq!(latest, UNIX_EPOCH + Duration::from_secs(6_000_000_000));
}

#[test]
fn directory_mtime_counts() {
    let tmp = TempDir::new().unwrap();
    let d = tmp.path().join("dir");
    fs::create_dir_all(&d).unwrap();

    let f = d.join("file.txt");
    fs::write(&f, "x").unwrap();
    set_file_mtime(&f, FileTime::from_unix_time(5_800_000_000, 0)).unwrap();

    // Touch the directory mtime to be newest (needs to be last op)
    set_file_mtime(&d, FileTime::from_unix_time(6_100_000_000, 0)).unwrap();

    let opts = Options::default();
    let latest = latest_mtime([tmp.path()], &opts).unwrap();
    assert_eq!(latest, UNIX_EPOCH + Duration::from_secs(6_100_000_000));
}

#[test]
fn backslash_patterns_are_normalized() {
    let tmp = TempDir::new().unwrap();
    let sub = tmp.path().join("sub");
    fs::create_dir_all(&sub).unwrap();

    let f = sub.join("x.txt");
    fs::write(&f, "x").unwrap();
    set_file_mtime(&f, FileTime::from_unix_time(5_800_000_000, 0)).unwrap();

    // Use Windows-style pattern
    let opts = Options::default().cwd(tmp.path()).include([r"sub\*.txt"]);
    let latest = latest_mtime([tmp.path()], &opts).unwrap();
    assert_eq!(latest, UNIX_EPOCH + Duration::from_secs(5_800_000_000));
}

#[test]
fn invalid_glob_is_error() {
    let tmp = TempDir::new().unwrap();
    fs::write(tmp.path().join("ok.txt"), "x").unwrap();

    let opts = Options::default().include(["[oops"]);
    let err = latest_mtime([tmp.path()], &opts).unwrap_err();
    assert!(matches!(err, Error::InvalidGlob { .. }));
}

#[test]
fn all_files_excluded_returns_error() {
    let tmp = TempDir::new().unwrap();
    let dir = tmp.path().join("subdir");
    fs::create_dir(&dir).unwrap();

    let a = dir.join("file.log");
    fs::write(&a, "a").unwrap();

    let opts = Options::default().cwd(tmp.path()).exclude(["*.log"]);

    let result = latest_mtime(["subdir/*.log"], &opts);

    println!("latest_mtime result = {:?}", result);

    assert!(matches!(result, Err(Error::NoneChecked { .. })));

    let opts = Options::default()
        .cwd(tmp.path())
        .include(["*.log"])
        .exclude(["*.log"]);

    let result = latest_mtime(["subdir"], &opts);

    println!("latest_mtime result = {:?}", result);

    assert!(matches!(result, Err(Error::NoneChecked { .. })));

    let opts = Options::default().cwd(tmp.path()).include(["*.txt"]);

    let result = latest_mtime(["subdir"], &opts);

    println!("latest_mtime result = {:?}", result);

    assert!(matches!(result, Err(Error::NoneChecked { .. })));
}

#[test]
fn gitignore_excludes_when_enabled() {
    let tmp = TempDir::new().unwrap();
    // Newest file is a .log
    let keep = tmp.path().join("keep.txt");
    let skip = tmp.path().join("skip.log");
    fs::write(&keep, "x").unwrap();
    fs::write(&skip, "y").unwrap();

    set_file_mtime(&keep, FileTime::from_unix_time(5_800_000_000, 0)).unwrap();
    set_file_mtime(&skip, FileTime::from_unix_time(6_000_000_000, 0)).unwrap();

    // Ignore all *.log via .gitignore
    fs::create_dir(tmp.path().join(".git")).unwrap();
    fs::write(tmp.path().join(".gitignore"), "*.log\n").unwrap();

    // With gitignore=false, the .log "wins"
    let latest = latest_mtime([tmp.path()], &Options::default().gitignore(false)).unwrap();
    assert_eq!(latest, UNIX_EPOCH + Duration::from_secs(6_000_000_000));

    // With gitignore=true, .log is ignored; keep.txt "wins"
    let latest = latest_mtime([tmp.path()], &Options::default().gitignore(true)).unwrap();
    assert_eq!(latest, UNIX_EPOCH + Duration::from_secs(5_800_000_000));
}

#[test]
fn gitignore_scopes_to_subdir() {
    let tmp = TempDir::new().unwrap();
    let sub = tmp.path().join("sub");
    fs::create_dir_all(&sub).unwrap();

    let top_tmp = tmp.path().join("top.tmp");
    let sub_tmp = sub.join("sub.tmp");
    fs::write(&top_tmp, "a").unwrap();
    fs::write(&sub_tmp, "b").unwrap();

    set_file_mtime(&top_tmp, FileTime::from_unix_time(5_900_000_000, 0)).unwrap();
    set_file_mtime(&sub_tmp, FileTime::from_unix_time(6_000_000_000, 0)).unwrap();

    // Only ignore *.tmp inside sub/
    fs::create_dir(tmp.path().join(".git")).unwrap();
    fs::write(sub.join(".gitignore"), "*.tmp\n").unwrap();

    // With gitignore=true, sub/tmp is ignored, so top.tmp wins (even though older dir depth etc.)
    let latest = latest_mtime([tmp.path()], &Options::default().gitignore(true)).unwrap();
    assert_eq!(latest, UNIX_EPOCH + Duration::from_secs(5_900_000_000));
}

#[test]
fn gitignore_disabled_has_no_effect() {
    let tmp = TempDir::new().unwrap();
    let f1 = tmp.path().join("a.log");
    let f2 = tmp.path().join("b.txt");
    fs::write(&f1, "1").unwrap();
    fs::write(&f2, "2").unwrap();

    set_file_mtime(&f1, FileTime::from_unix_time(6_100_000_000, 0)).unwrap(); // newest
    set_file_mtime(&f2, FileTime::from_unix_time(5_800_000_000, 0)).unwrap();

    // .gitignore that would exclude *.log if enabled
    fs::write(tmp.path().join(".gitignore"), "*.log\n").unwrap();

    // gitignore(false) => .gitignore ignored; .log is counted
    let latest = latest_mtime([tmp.path()], &Options::default().gitignore(false)).unwrap();
    assert_eq!(latest, UNIX_EPOCH + Duration::from_secs(6_100_000_000));
}

#[test]
fn include_whitelist_overrides_gitignore_exclude() {
    let tmp = TempDir::new().unwrap();
    fs::create_dir(tmp.path().join(".git")).unwrap();

    let kept_by_include = tmp.path().join("keep.txt");
    let other = tmp.path().join("other.rs");
    fs::write(&kept_by_include, "k").unwrap();
    fs::write(&other, "o").unwrap();

    // .gitignore excludes *.txt, but include(["*.txt"]) should whitelist it
    fs::write(tmp.path().join(".gitignore"), "*.txt\n").unwrap();

    set_file_mtime(&kept_by_include, FileTime::from_unix_time(6_000_000_000, 0)).unwrap(); // newest
    set_file_mtime(&other, FileTime::from_unix_time(5_800_000_000, 0)).unwrap();

    // CWD at tmp so include is base-relative; whitelist mode active due to include
    let opts = Options::default()
        .cwd(tmp.path())
        .gitignore(true)
        .include(["*.txt"]);
    let latest = latest_mtime([tmp.path()], &opts).unwrap();

    // Despite .gitignore, the whitelisted *.txt should be considered and win
    assert_eq!(latest, UNIX_EPOCH + Duration::from_secs(6_000_000_000));
}

#[test]
fn gitignore_only_applies_to_repo_roots_in_mixed_roots() {
    let repo = TempDir::new().unwrap();
    let nonrepo = TempDir::new().unwrap();

    // Make the first root look like a git repo with a .gitignore
    fs::create_dir(repo.path().join(".git")).unwrap();
    fs::write(repo.path().join(".gitignore"), "*.new\n").unwrap();

    let repo_keep = repo.path().join("keep.txt");
    let repo_new = repo.path().join("ignore_me.new");
    fs::write(&repo_keep, "rk").unwrap();
    fs::write(&repo_new, "rn").unwrap();

    set_file_mtime(&repo_keep, FileTime::from_unix_time(5_800_000_000, 0)).unwrap();
    set_file_mtime(&repo_new, FileTime::from_unix_time(6_000_000_000, 0)).unwrap(); // ignored in repo by .gitignore

    // Non-repo root (no .git). Newest file lives here and should NOT be ignored.
    let nonrepo_new = nonrepo.path().join("newest.new");
    fs::write(&nonrepo_new, "nn").unwrap();
    set_file_mtime(&nonrepo_new, FileTime::from_unix_time(6_100_000_000, 0)).unwrap();

    // With gitignore=true, the repo root ignores *.new; non-repo root does not consult gitignore
    let opts = Options::default().gitignore(true);
    let latest = latest_mtime([repo.path(), nonrepo.path()], &opts).unwrap();

    // The non-repo newest.new should win overall
    assert_eq!(latest, UNIX_EPOCH + Duration::from_secs(6_100_000_000));
}

#[test]
fn clamps_pre_unix_epoch_mtime_and_still_finds_latest() {
    let tmp = TempDir::new().unwrap();

    let old = tmp.path().join("old.txt");
    let new = tmp.path().join("new.txt");
    fs::write(&old, "o").unwrap();
    fs::write(&new, "n").unwrap();

    // Pre-epoch mtime (should clamp to 0 and not panic)
    set_file_mtime(&old, FileTime::from_unix_time(-1, 0)).unwrap();
    // Far-future newer mtime
    set_file_mtime(&new, FileTime::from_unix_time(5_800_000_000, 0)).unwrap();

    let latest = latest_mtime([tmp.path()], &Options::default()).unwrap();
    assert_eq!(latest, UNIX_EPOCH + Duration::from_secs(5_800_000_000));
}
