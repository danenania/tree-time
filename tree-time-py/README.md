# tree-time

Fast, parallel file modification time checking for Python, built with Rust.

Get the latest modification time across directories, files, or glob patterns with nanosecond precision. Perfect for cache invalidation, build systems, and file watching.

## Features

- **Nanosecond precision** - Default int output provides maximum accuracy
- **Blazing fast** - Parallel Rust implementation via PyO3
- **Glob support** - Check multiple paths and patterns at once
- **Gitignore aware** - Optionally respect .gitignore rules
- **Cross-platform** - Works on macOS, Linux, and Windows
- **Type hints** - Full type stubs included

## Installation

```bash
pip install tree-time
```

**Prebuilt wheels included** — No Rust toolchain required. Binary wheels are provided for:
- macOS (x86_64, arm64) - Python 3.9–3.12
- Linux (x86_64, aarch64) - Python 3.9–3.12 (manylinux_2_17)

## Quick Start

```python
from tree_time import latest_mtime

# Get latest mtime as nanoseconds (int)
ns = latest_mtime("src", "README.md")
print(ns)  # 1728345678123456789
```

## API

### `latest_mtime(*paths, **options)`

Returns the latest modification time as **nanoseconds** since UNIX epoch (as int).

This is the default and canonical form - provides maximum precision for cache invalidation.

```python
from tree_time import latest_mtime

ns = latest_mtime("src", "README.md")
print(ns)  # 1728345678123456789
```

### `latest_mtime_ms(*paths, **options)`

Returns the latest modification time as **milliseconds** since UNIX epoch (as int).

Truncated (not rounded) for consistency.

```python
from tree_time import latest_mtime_ms

ms = latest_mtime_ms("src")
print(ms)  # 1728345678123
```

### `latest_mtime_datetime(*paths, **options)`

Returns the latest modification time as a **datetime.datetime** object (timezone-aware UTC).

```python
from tree_time import latest_mtime_datetime

dt = latest_mtime_datetime("src", "tests")
print(dt.isoformat())  # 2024-10-03T18:07:58.123456+00:00
```

### `latest_mtime_rfc3339(*paths, **options)`

Returns the latest modification time as an **RFC3339 UTC timestamp** string with nanosecond precision.

```python
from tree_time import latest_mtime_rfc3339

timestamp = latest_mtime_rfc3339(".")
print(timestamp)  # "2024-10-03T18:07:58.123456789Z"
```

## Options

All functions accept optional keyword arguments:

- `exclude` - List of glob patterns to exclude
- `include` - List of glob patterns to include
- `follow_symlinks` - Follow symbolic links (default: False)
- `gitignore` - Respect .gitignore files (default: False)
- `ignore_hidden` - Ignore hidden files/dotfiles (default: False)
- `max_depth` - Maximum directory depth to traverse
- `threads` - Number of worker threads (auto if omitted)
- `timeout_ms` - Timeout in milliseconds
- `cwd` - Working directory for relative paths

### Example with Options

```python
from tree_time import latest_mtime

ns = latest_mtime("src", "tests",
    exclude=["*.tmp", "*.log"],
    gitignore=True,
    threads=4,
    max_depth=5
)
```

## Error Handling

All functions raise standard Python exceptions:

```python
from tree_time import latest_mtime

try:
    latest_mtime()
except ValueError as e:
    print(e)  # "no paths were checked"
```

Common exceptions:
- `ValueError` - No valid paths provided, malformed glob pattern, or invalid parameters
- `TimeoutError` - Operation exceeded timeout limit
- `RuntimeError` - I/O errors or other runtime issues

## Examples

### Basic Usage

```python
from tree_time import latest_mtime

ns = latest_mtime("src")
print(f"Latest mtime: {ns} ns")
```

### Multiple Paths

```python
from tree_time import latest_mtime

ns = latest_mtime(
    "src/**/*.py",
    "tests/**/*.py",
    "pyproject.toml"
)
```

### With Gitignore Support

```python
from tree_time import latest_mtime

ns = latest_mtime(".",
    gitignore=True,
    exclude=["*.tmp"]
)
```

### Timeout Protection

```python
from tree_time import latest_mtime

try:
    latest_mtime("/large/directory",
        timeout_ms=5000  # 5 second timeout
    )
except TimeoutError:
    print("Operation timed out!")
```

### Cache Invalidation

```python
from tree_time import latest_mtime
import json
from pathlib import Path

def get_cached_data():
    cache_file = Path(".cache/data.json")
    cache = json.loads(cache_file.read_text())

    # Check if source files changed
    current_mtime = latest_mtime("src/**/*.py")

    if current_mtime > int(cache["mtime"]):
        # Cache is stale, regenerate
        new_data = generate_data()
        cache_file.write_text(json.dumps({
            "mtime": str(current_mtime),
            "data": new_data
        }))
        return new_data

    return cache["data"]
```

### Human-Friendly Display

```python
from tree_time import latest_mtime_datetime

dt = latest_mtime_datetime("src")
print(f"Last modified: {dt.strftime('%Y-%m-%d %H:%M:%S %Z')}")
```

### All Format Variants

```python
from tree_time import (
    latest_mtime,
    latest_mtime_ms,
    latest_mtime_datetime,
    latest_mtime_rfc3339
)

# Nanosecond precision (default)
ns = latest_mtime("src")
print(f"Nanoseconds: {ns}")

# Milliseconds
ms = latest_mtime_ms("src")
print(f"Milliseconds: {ms}")

# Python datetime
dt = latest_mtime_datetime("src")
print(f"Datetime: {dt.isoformat()}")

# RFC3339 string
rfc = latest_mtime_rfc3339("src")
print(f"RFC3339: {rfc}")
```

## Building from Source

**Optional** — Only needed if you want to modify the extension or use an unsupported platform.

Requires Rust toolchain (1.70+) and Python 3.9+.

```bash
# Install maturin
pip install maturin

# Build and install in development mode
maturin develop

# Run tests
pytest tests/

# Build wheel
maturin build --release
```

## Performance

tree-time is built with Rust and uses parallel directory traversal for maximum performance. Benchmarks show significant speedups over native Python file system operations, especially for large directory trees.

## Type Hints

Full type stubs are included for type checkers like mypy:

```python
from datetime import datetime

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
) -> int: ...

def latest_mtime_ms(*paths: str, **options) -> int: ...
def latest_mtime_datetime(*paths: str, **options) -> datetime: ...
def latest_mtime_rfc3339(*paths: str, **options) -> str: ...
```

## License

MIT

## See Also

- [tree-time-cli](../tree-time-cli/README.md) - Command-line interface
- [tree-time (Node.js)](../tree-time-node/README.md) - Node.js bindings
- [tree-time (Ruby)](../tree-time-rb/README.md) - Ruby bindings
- [tree-time-core](../tree-time-core) - Core Rust library
