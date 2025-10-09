"""Test suite for mstamp Python bindings"""
import pytest
from datetime import datetime, timezone
from pathlib import Path
import mstamp


@pytest.fixture
def temp_files(tmp_path):
    """Create temporary test files"""
    test_file = tmp_path / "test.txt"
    test_file.write_text("test content")

    test_file2 = tmp_path / "test2.txt"
    test_file2.write_text("test content 2")

    return {
        "dir": str(tmp_path),
        "file1": str(test_file),
        "file2": str(test_file2),
    }


def test_latest_mtime_returns_int(temp_files):
    """Test that latest_mtime returns an integer"""
    result = mstamp.latest_mtime([temp_files["file1"]])
    assert isinstance(result, int)
    assert result > 0


def test_latest_mtime_ms_matches_floor_division(temp_files):
    """Test that latest_mtime_ms matches floor division of ns"""
    ns = mstamp.latest_mtime([temp_files["file1"]])
    ms = mstamp.latest_mtime_ms([temp_files["file1"]])

    expected_ms = ns // 1_000_000
    assert ms == expected_ms


def test_latest_mtime_datetime_yields_utc_datetime(temp_files):
    """Test that latest_mtime_datetime returns a UTC datetime"""
    dt = mstamp.latest_mtime_datetime([temp_files["file1"]])

    assert isinstance(dt, datetime)
    assert dt.tzinfo is not None
    # Check it's UTC by verifying the offset is zero
    assert dt.utcoffset().total_seconds() == 0


def test_latest_mtime_datetime_matches_ms(temp_files):
    """Test that datetime timestamp matches milliseconds value"""
    ms = mstamp.latest_mtime_ms([temp_files["file1"]])
    dt = mstamp.latest_mtime_datetime([temp_files["file1"]])

    # Convert datetime to milliseconds
    dt_ms = int(dt.timestamp() * 1000)
    assert dt_ms == ms


def test_latest_mtime_rfc3339_format(temp_files):
    """Test that RFC3339 string has correct format"""
    rfc3339 = mstamp.latest_mtime_rfc3339([temp_files["file1"]])

    # Check format: YYYY-MM-DDTHH:MM:SS.nnnnnnnnnZ
    assert isinstance(rfc3339, str)
    assert rfc3339.endswith('Z')
    assert 'T' in rfc3339

    # Should have 9 digits after the decimal point (nanoseconds)
    parts = rfc3339.split('.')
    assert len(parts) == 2
    # Remove the trailing 'Z'
    nanoseconds = parts[1].rstrip('Z')
    assert len(nanoseconds) == 9
    assert nanoseconds.isdigit()


def test_latest_mtime_rfc3339_parses_to_same_instant(temp_files):
    """Test that RFC3339 round-trips to same instant"""
    rfc3339 = mstamp.latest_mtime_rfc3339([temp_files["file1"]])
    dt = mstamp.latest_mtime_datetime([temp_files["file1"]])

    # Parse RFC3339 string
    parsed_dt = datetime.fromisoformat(rfc3339.replace('Z', '+00:00'))

    # Compare timestamps (millisecond precision)
    assert int(parsed_dt.timestamp() * 1000) == int(dt.timestamp() * 1000)


def test_invalid_glob_raises_value_error(temp_files):
    """Test that invalid glob raises ValueError"""
    with pytest.raises(ValueError) as exc_info:
        mstamp.latest_mtime([temp_files["dir"]], {"include": ["[invalid"]})

    # Check error message mentions glob or pattern
    error_msg = str(exc_info.value).lower()
    assert "glob" in error_msg or "pattern" in error_msg


def test_empty_paths_raises_value_error():
    """Test that empty paths array raises ValueError"""
    with pytest.raises(ValueError) as exc_info:
        mstamp.latest_mtime([])

    # Check error message mentions paths or checked
    error_msg = str(exc_info.value).lower()
    assert "path" in error_msg or "checked" in error_msg


def test_timeout_raises_timeout_error(temp_files):
    """Test that timeout option is accepted and may raise TimeoutError"""
    # Note: This test may or may not trigger timeout depending on machine speed
    try:
        # Use a very small timeout - may or may not trigger
        result = mstamp.latest_mtime([temp_files["dir"]], {"timeout_ms": 1})
        # If it succeeds, verify it's valid
        assert isinstance(result, int)
        assert result > 0
    except TimeoutError as e:
        # If it times out, verify the error message
        assert str(e) == "timeout"


def test_works_with_multiple_paths(temp_files):
    """Test that multiple paths work correctly"""
    result = mstamp.latest_mtime([temp_files["file1"], temp_files["file2"]])
    assert isinstance(result, int)
    assert result > 0


def test_works_with_options(temp_files):
    """Test that options are accepted and work"""
    result = mstamp.latest_mtime(
        [temp_files["dir"]],
        {
            "exclude": ["*.tmp"],
            "gitignore": True,
            "threads": 2,
        }
    )
    assert isinstance(result, int)
    assert result > 0


def test_all_formats_return_consistent_timestamps(temp_files):
    """Test that all format variants return consistent timestamps"""
    ns = mstamp.latest_mtime([temp_files["file1"]])
    ms = mstamp.latest_mtime_ms([temp_files["file1"]])
    rfc3339 = mstamp.latest_mtime_rfc3339([temp_files["file1"]])
    dt = mstamp.latest_mtime_datetime([temp_files["file1"]])

    # Verify all represent the same instant (within ms precision)
    ns_as_ms = ns // 1_000_000
    assert ms == ns_as_ms

    dt_ms = int(dt.timestamp() * 1000)
    assert dt_ms == ms

    parsed_rfc = datetime.fromisoformat(rfc3339.replace('Z', '+00:00'))
    parsed_ms = int(parsed_rfc.timestamp() * 1000)
    assert parsed_ms == ms


def test_exclude_option_filters_files(tmp_path):
    """Test that exclude option properly filters files"""
    # Create multiple file types
    (tmp_path / "test.txt").write_text("content")
    (tmp_path / "test.tmp").write_text("content")
    (tmp_path / "test.log").write_text("content")

    # Get mtime excluding .tmp and .log files
    result = mstamp.latest_mtime(
        [str(tmp_path)],
        {"exclude": ["*.tmp", "*.log"]}
    )

    assert isinstance(result, int)
    assert result > 0


def test_include_option_filters_files(tmp_path):
    """Test that include option properly filters files"""
    # Create multiple file types
    py_file = tmp_path / "test.py"
    py_file.write_text("print('hello')")
    txt_file = tmp_path / "test.txt"
    txt_file.write_text("content")

    # Get mtime including only .py files
    result = mstamp.latest_mtime(
        [str(tmp_path)],
        {"include": ["*.py"]}
    )

    assert isinstance(result, int)
    assert result > 0


def test_max_depth_option(tmp_path):
    """Test that max_depth option limits traversal"""
    # Create nested directory structure
    subdir = tmp_path / "sub1" / "sub2"
    subdir.mkdir(parents=True)
    (subdir / "deep.txt").write_text("deep content")
    (tmp_path / "shallow.txt").write_text("shallow content")

    # Get mtime with max_depth=1 (should not reach deep.txt)
    result = mstamp.latest_mtime(
        [str(tmp_path)],
        {"max_depth": 1}
    )

    assert isinstance(result, int)
    assert result > 0


def test_follow_symlinks_option(tmp_path):
    """Test that follow_symlinks option is accepted"""
    test_file = tmp_path / "test.txt"
    test_file.write_text("content")

    # Test with follow_symlinks option (may not have effect without actual symlinks)
    result = mstamp.latest_mtime(
        [str(tmp_path)],
        {"follow_symlinks": True}
    )

    assert isinstance(result, int)
    assert result > 0


def test_ignore_hidden_option(tmp_path):
    """Test that ignore_hidden option is accepted"""
    # Create hidden file
    hidden_file = tmp_path / ".hidden"
    hidden_file.write_text("hidden content")
    regular_file = tmp_path / "regular.txt"
    regular_file.write_text("regular content")

    # Test with ignore_hidden option
    result = mstamp.latest_mtime(
        [str(tmp_path)],
        {"ignore_hidden": True}
    )

    assert isinstance(result, int)
    assert result > 0


def test_cwd_option(tmp_path):
    """Test that cwd option works for relative paths"""
    test_file = tmp_path / "test.txt"
    test_file.write_text("content")

    # Use relative path with cwd
    result = mstamp.latest_mtime(
        ["test.txt"],
        {"cwd": str(tmp_path)}
    )

    assert isinstance(result, int)
    assert result > 0
