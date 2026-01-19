"""Type stubs for tree_time module"""
from datetime import datetime
from typing import Any

def latest_mtime(
    *paths: str,
    exclude: list[str] | None = None,
    include: list[str] | None = None,
    follow_symlinks: bool = False,
    gitignore: bool = False,
    ignore_hidden: bool = False,
    max_depth: int | None = None,
    threads: int | None = None,
    timeout_ms: int | None = None,
    cwd: str | None = None,
) -> int:
    """
    Returns the latest modification time as nanoseconds since UNIX epoch.

    Args:
        *paths: Variable number of file/directory paths to check
        exclude: Glob patterns to exclude
        include: Glob patterns to include
        follow_symlinks: Whether to follow symlinks
        gitignore: Whether to respect .gitignore files
        ignore_hidden: Whether to ignore hidden files
        max_depth: Maximum directory traversal depth
        threads: Number of worker threads
        timeout_ms: Timeout in milliseconds
        cwd: Current working directory for relative paths

    Returns:
        Nanoseconds since UNIX epoch

    Raises:
        ValueError: If paths are invalid or glob patterns are malformed
        TimeoutError: If the operation times out
        RuntimeError: For other errors
    """
    ...

def latest_mtime_ms(
    *paths: str,
    exclude: list[str] | None = None,
    include: list[str] | None = None,
    follow_symlinks: bool = False,
    gitignore: bool = False,
    ignore_hidden: bool = False,
    max_depth: int | None = None,
    threads: int | None = None,
    timeout_ms: int | None = None,
    cwd: str | None = None,
) -> int:
    """
    Returns the latest modification time as milliseconds since UNIX epoch.

    Args:
        *paths: Variable number of file/directory paths to check
        exclude: Glob patterns to exclude
        include: Glob patterns to include
        follow_symlinks: Whether to follow symlinks
        gitignore: Whether to respect .gitignore files
        ignore_hidden: Whether to ignore hidden files
        max_depth: Maximum directory traversal depth
        threads: Number of worker threads
        timeout_ms: Timeout in milliseconds
        cwd: Current working directory for relative paths

    Returns:
        Milliseconds since UNIX epoch (floor division of nanoseconds)

    Raises:
        ValueError: If paths are invalid or glob patterns are malformed
        TimeoutError: If the operation times out
        RuntimeError: For other errors
    """
    ...

def latest_mtime_datetime(
    *paths: str,
    exclude: list[str] | None = None,
    include: list[str] | None = None,
    follow_symlinks: bool = False,
    gitignore: bool = False,
    ignore_hidden: bool = False,
    max_depth: int | None = None,
    threads: int | None = None,
    timeout_ms: int | None = None,
    cwd: str | None = None,
) -> datetime:
    """
    Returns the latest modification time as a UTC datetime object.

    Args:
        *paths: Variable number of file/directory paths to check
        exclude: Glob patterns to exclude
        include: Glob patterns to include
        follow_symlinks: Whether to follow symlinks
        gitignore: Whether to respect .gitignore files
        ignore_hidden: Whether to ignore hidden files
        max_depth: Maximum directory traversal depth
        threads: Number of worker threads
        timeout_ms: Timeout in milliseconds
        cwd: Current working directory for relative paths

    Returns:
        Timezone-aware UTC datetime object

    Raises:
        ValueError: If paths are invalid or glob patterns are malformed
        TimeoutError: If the operation times out
        RuntimeError: For other errors
    """
    ...

def latest_mtime_rfc3339(
    *paths: str,
    exclude: list[str] | None = None,
    include: list[str] | None = None,
    follow_symlinks: bool = False,
    gitignore: bool = False,
    ignore_hidden: bool = False,
    max_depth: int | None = None,
    threads: int | None = None,
    timeout_ms: int | None = None,
    cwd: str | None = None,
) -> str:
    """
    Returns the latest modification time as an RFC3339 UTC timestamp string.

    Args:
        *paths: Variable number of file/directory paths to check
        exclude: Glob patterns to exclude
        include: Glob patterns to include
        follow_symlinks: Whether to follow symlinks
        gitignore: Whether to respect .gitignore files
        ignore_hidden: Whether to ignore hidden files
        max_depth: Maximum directory traversal depth
        threads: Number of worker threads
        timeout_ms: Timeout in milliseconds
        cwd: Current working directory for relative paths

    Returns:
        RFC3339 timestamp string with nanosecond precision and Z suffix

    Raises:
        ValueError: If paths are invalid or glob patterns are malformed
        TimeoutError: If the operation times out
        RuntimeError: For other errors
    """
    ...
