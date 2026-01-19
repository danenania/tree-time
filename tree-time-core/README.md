# tree-time

Fast, parallel file modification time scanning library for Rust.

Get the latest modification time across directories, files, or glob patterns with nanosecond precision. Designed for build systems, cache invalidation, and file watching tools.

## Installation

Add to your `Cargo.toml`:

```toml
[dependencies]
tree-time = "0.1"
```

Or via cargo:

```bash
cargo add tree-time
```

## Quick Start

```rust
use tree_time_core::{latest_mtime, Options};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Get latest mtime for a directory
    let mtime = latest_mtime(&["src"], &Options::default())?;
    println!("Latest mtime: {:?}", mtime);

    Ok(())
}
```

## API

### `latest_mtime(paths, options) -> Result<SystemTime, Error>`

Returns the latest modification time across all specified paths.

**Parameters:**
- `paths` - Iterator of paths (directories, files, or glob patterns)
- `options` - `Options` struct for filtering and traversal configuration

**Returns:** `SystemTime` representing the latest modification time found

```rust
use tree_time::{latest_mtime, Options};
use std::time::SystemTime;

let mtime: SystemTime = latest_mtime(&["src", "Cargo.toml"], &Options::default())?;
```

## Options

Configure traversal and filtering behavior:

```rust
use tree_time::Options;
use std::time::Duration;

let opts = Options::default()
    .exclude(vec!["*.tmp".to_string(), "target/**".to_string()])
    .include(vec!["*.rs".to_string()])
    .follow_symlinks(true)
    .gitignore(true)
    .ignore_hidden(true)
    .max_depth(Some(5))
    .threads(Some(4))
    .timeout(Some(Duration::from_millis(5000)));

let mtime = latest_mtime(&["src"], &opts)?;
```

### Available Options

| Option | Type | Default | Description |
|--------|------|---------|-------------|
| `exclude` | `Vec<String>` | `[]` | Glob patterns to exclude |
| `include` | `Vec<String>` | `[]` | Only include paths matching these patterns |
| `follow_symlinks` | `bool` | `false` | Follow symbolic links |
| `gitignore` | `bool` | `false` | Respect `.gitignore` files |
| `ignore_hidden` | `bool` | `false` | Ignore hidden files/dotfiles |
| `max_depth` | `Option<usize>` | `None` | Maximum directory depth to traverse |
| `threads` | `Option<usize>` | `None` | Number of worker threads (auto if None) |
| `timeout` | `Option<Duration>` | `None` | Operation timeout |

## Error Handling

All errors are returned as `tree_time::Error`:

```rust
use tree_time::{latest_mtime, Options, Error};

match latest_mtime(&["nonexistent"], &Options::default()) {
    Ok(mtime) => println!("Latest: {:?}", mtime),
    Err(Error::NoneChecked) => eprintln!("No valid paths found"),
    Err(Error::Timeout) => eprintln!("Operation timed out"),
    Err(Error::InvalidGlob { pattern, message, .. }) => {
        eprintln!("Invalid glob '{}': {}", pattern, message)
    }
    Err(e) => eprintln!("Error: {}", e),
}
```

### Error Variants

- `NoneChecked` - No paths were successfully scanned
- `Timeout` - Operation exceeded configured timeout
- `InvalidGlob` - Malformed glob pattern
- `InvalidParams` - Invalid configuration parameters
- `CompileFilters` - Failed to compile include/exclude filters
- `Io` - I/O error during traversal

## Examples

### Basic Usage

```rust
use tree_time::{latest_mtime, Options};

// Single directory
let mtime = latest_mtime(&["src"], &Options::default())?;

// Multiple paths
let mtime = latest_mtime(&["src", "tests", "Cargo.toml"], &Options::default())?;
```

### With Filtering

```rust
use tree_time::{latest_mtime, Options};

let opts = Options::default()
    .exclude(vec!["target/**".to_string(), "*.tmp".to_string()])
    .include(vec!["*.rs".to_string(), "*.toml".to_string()]);

let mtime = latest_mtime(&["src", "tests"], &opts)?;
```

### Respect Gitignore

```rust
use tree_time::{latest_mtime, Options};

let opts = Options::default()
    .gitignore(true)
    .exclude(vec!["*.log".to_string()]);

// Automatically skips files listed in .gitignore
let mtime = latest_mtime(&["."], &opts)?;
```

### Cache Invalidation

```rust
use tree_time::{latest_mtime, Options};
use std::fs;
use std::time::SystemTime;

fn should_rebuild(src_dirs: &[&str], last_build: SystemTime) -> Result<bool, Box<dyn std::error::Error>> {
    let current_mtime = latest_mtime(src_dirs, &Options::default())?;
    Ok(current_mtime > last_build)
}

// Usage in build script
let last_build_time = fs::metadata("target/output.bin")?.modified()?;
if should_rebuild(&["src", "assets"], last_build_time)? {
    println!("cargo:rerun-if-changed=src");
    // Trigger rebuild
}
```

### With Timeout

```rust
use tree_time::{latest_mtime, Options, Error};
use std::time::Duration;

let opts = Options::default()
    .timeout(Some(Duration::from_secs(5)));

match latest_mtime(&["/large/directory"], &opts) {
    Ok(mtime) => println!("Success: {:?}", mtime),
    Err(Error::Timeout) => eprintln!("Scan took too long"),
    Err(e) => eprintln!("Error: {}", e),
}
```

### Convert SystemTime to Formats

```rust
use tree_time::{latest_mtime, Options};
use std::time::UNIX_EPOCH;

let mtime = latest_mtime(&["src"], &Options::default())?;

// To nanoseconds
let nanos = mtime.duration_since(UNIX_EPOCH)?.as_nanos();
println!("Nanoseconds: {}", nanos);

// To milliseconds
let millis = mtime.duration_since(UNIX_EPOCH)?.as_millis();
println!("Milliseconds: {}", millis);

// To RFC3339 (requires chrono)
// let datetime = chrono::DateTime::<chrono::Utc>::from(mtime);
// println!("RFC3339: {}", datetime.to_rfc3339());
```

## Performance

- **Parallel traversal** - Uses multiple threads for directory scanning
- **Lock-free atomic updates** - Maximum timestamp tracked with atomic operations
- **Efficient filtering** - Glob patterns compiled once, applied during traversal
- **Lazy evaluation** - Stops early on timeout or errors

Benchmarks show significant speedups over sequential scanning, especially for large directory trees.

## Use Cases

- **Build systems** - Determine if source files changed since last build
- **Cache invalidation** - Check if cached data is stale
- **File watching** - Poll for changes in development tools
- **Incremental compilation** - Track dependencies for smart rebuilds
- **CI/CD pipelines** - Skip expensive operations when files haven't changed

## Thread Safety

`latest_mtime` is thread-safe and can be called concurrently from multiple threads. Internal state uses atomic operations for lock-free coordination.

## License

MIT

## See Also

- [tree-time-cli](../tree-time-cli/README.md) - Command-line interface
- [tree-time (Node.js)](../tree-time-node/README.md) - Node.js bindings
- [tree-time (Python)](../tree-time-py/README.md) - Python bindings
- [tree-time (Ruby)](../tree-time-rb/README.md) - Ruby bindings
