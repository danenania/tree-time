use assert_cmd::Command;
use std::fs;
use tempfile::TempDir;

#[test]
fn test_basic_run() {
    let tmpdir = TempDir::new().unwrap();
    let tmpdir_path = tmpdir.path().to_str().unwrap();

    // Create a test file
    fs::write(tmpdir.path().join("test.txt"), "hello").unwrap();

    let mut cmd = Command::cargo_bin("tree-time").unwrap();
    let output = cmd.arg(tmpdir_path).assert().success().get_output().stdout.clone();

    let output_str = String::from_utf8_lossy(&output);
    // Should output numeric value (nanoseconds by default)
    assert!(output_str.trim().chars().all(|c| c.is_ascii_digit()));
}

#[test]
fn test_format_ms() {
    let tmpdir = TempDir::new().unwrap();
    let tmpdir_path = tmpdir.path().to_str().unwrap();

    // Create a test file
    fs::write(tmpdir.path().join("test.txt"), "hello").unwrap();

    let mut cmd = Command::cargo_bin("tree-time").unwrap();
    let output = cmd.arg(tmpdir_path).arg("--ms").assert().success().get_output().stdout.clone();

    let output_str = String::from_utf8_lossy(&output);
    // Should output integer milliseconds
    let trimmed = output_str.trim();
    assert!(trimmed.chars().all(|c| c.is_ascii_digit()), "Expected digits, got: {}", trimmed);
    // Milliseconds should be shorter than nanoseconds
    assert!(trimmed.len() < 20, "MS output too long: {}", trimmed);
}

#[test]
fn test_format_date() {
    let tmpdir = TempDir::new().unwrap();
    let tmpdir_path = tmpdir.path().to_str().unwrap();

    // Create a test file
    fs::write(tmpdir.path().join("test.txt"), "hello").unwrap();

    let mut cmd = Command::cargo_bin("tree-time").unwrap();
    let output = cmd.arg(tmpdir_path).arg("--date").assert().success().get_output().stdout.clone();

    let output_str = String::from_utf8_lossy(&output);
    let trimmed = output_str.trim();

    // Should output RFC3339 format ending with Z
    assert!(trimmed.ends_with('Z'), "Expected RFC3339 ending with Z, got: {}", trimmed);
    assert!(trimmed.contains('T'), "Expected RFC3339 with T separator, got: {}", trimmed);
    assert!(trimmed.contains('-'), "Expected RFC3339 with date dashes, got: {}", trimmed);
    assert!(trimmed.contains(':'), "Expected RFC3339 with time colons, got: {}", trimmed);
}

#[test]
fn test_mutual_exclusivity() {
    let tmpdir = TempDir::new().unwrap();
    let tmpdir_path = tmpdir.path().to_str().unwrap();

    // Create a test file
    fs::write(tmpdir.path().join("test.txt"), "hello").unwrap();

    let mut cmd = Command::cargo_bin("tree-time").unwrap();
    let output = cmd.arg(tmpdir_path).arg("--ms").arg("--date").assert().failure().code(2).get_output().stderr.clone();

    let stderr = String::from_utf8_lossy(&output);
    // Should mention the conflict
    assert!(stderr.contains("--ms") || stderr.contains("--date") || stderr.contains("conflict"));
}

#[test]
fn test_help() {
    let mut cmd = Command::cargo_bin("tree-time").unwrap();
    let output = cmd.arg("--help").assert().success().get_output().stdout.clone();

    let output_str = String::from_utf8_lossy(&output);
    assert!(output_str.contains("Usage:"));
}

#[test]
fn test_version() {
    let mut cmd = Command::cargo_bin("tree-time").unwrap();
    let output = cmd.arg("--version").assert().success().get_output().stdout.clone();

    let output_str = String::from_utf8_lossy(&output);
    assert!(output_str.contains("0.1.0"));
}
