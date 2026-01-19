# tree-time

Fast, parallel file modification time checking for Ruby, built with Rust.

Get the latest modification time across directories, files, or glob patterns with nanosecond precision. Perfect for cache invalidation, build systems, and file watching.

## Features

- **Nanosecond precision** - Default Integer output provides maximum accuracy
- **Blazing fast** - Parallel Rust implementation via Magnus
- **Glob support** - Check multiple paths and patterns at once
- **Gitignore aware** - Optionally respect .gitignore rules
- **Cross-platform** - Works on macOS, Linux, and Windows
- **Zero runtime dependencies** - Native extension is self-contained

## Installation

```bash
gem install tree-time
```

Or add to your Gemfile:

```ruby
gem 'tree-time'
```

**Native gems included** — No Rust toolchain or build tools required. Platform-specific gems are provided for:
- macOS (x86_64, arm64)
- Linux (x86_64, aarch64)

## Quick Start

```ruby
require "tree_time"

# Get latest mtime as nanoseconds (Integer)
ns = TreeTime.latest_mtime("src", "Gemfile")
puts ns  # 1728345678123456789
```

## API

### `TreeTime.latest_mtime(*paths, **options)`

Returns the latest modification time as **nanoseconds** since UNIX epoch (as Integer).

This is the default and canonical form - provides maximum precision for cache invalidation.

```ruby
require "tree_time"

ns = TreeTime.latest_mtime("src", "Gemfile")
puts ns  # 1728345678123456789
```

### `TreeTime.latest_mtime_ms(*paths, **options)`

Returns the latest modification time as **milliseconds** since UNIX epoch (as Integer).

Truncated (not rounded) for consistency.

```ruby
require "tree_time"

ms = TreeTime.latest_mtime_ms("src")
puts ms  # 1728345678123
```

### `TreeTime.latest_mtime_time(*paths, **options)`

Returns the latest modification time as a **Time** object (UTC).

Precision truncated to microseconds per Ruby's Time limitation.

```ruby
require "tree_time"

time = TreeTime.latest_mtime_time("src", "spec")
puts time.iso8601  # 2024-10-03T18:07:58Z
```

### `TreeTime.latest_mtime_rfc3339(*paths, **options)`

Returns the latest modification time as an **RFC3339 UTC timestamp** string with nanosecond precision.

```ruby
require "tree_time"

timestamp = TreeTime.latest_mtime_rfc3339(".")
puts timestamp  # "2024-10-03T18:07:58.123456789Z"
```

## Options

All functions accept optional keyword arguments:

- `exclude:` - Array of glob patterns to exclude
- `include:` - Array of glob patterns to include
- `follow_symlinks:` - Follow symbolic links (default: false)
- `gitignore:` - Respect .gitignore files (default: false)
- `ignore_hidden:` - Ignore hidden files/dotfiles (default: false)
- `max_depth:` - Maximum directory depth to traverse
- `threads:` - Number of worker threads (auto if omitted)
- `timeout_ms:` - Timeout in milliseconds
- `cwd:` - Working directory for relative paths

### Example with Options

```ruby
require "tree_time"

ns = TreeTime.latest_mtime("src", "spec",
  exclude: ["*.tmp", "*.log"],
  gitignore: true,
  threads: 4,
  max_depth: 5
)
```

## Error Handling

All functions raise standard Ruby exceptions:

```ruby
require "tree_time"

begin
  TreeTime.latest_mtime
rescue ArgumentError => e
  puts e.message  # "no paths were checked"
end
```

Common exceptions:
- `ArgumentError` - No valid paths provided, malformed glob pattern, or invalid parameters
- `Timeout::Error` - Operation exceeded timeout limit
- `RuntimeError` - I/O errors or other runtime issues

## Examples

### Basic Usage

```ruby
require "tree_time"

ns = TreeTime.latest_mtime("src")
puts "Latest mtime: #{ns} ns"
```

### Multiple Paths

```ruby
require "tree_time"

ns = TreeTime.latest_mtime(
  "lib/**/*.rb",
  "spec/**/*.rb",
  "Gemfile"
)
```

### With Gitignore Support

```ruby
require "tree_time"

ns = TreeTime.latest_mtime(".",
  gitignore: true,
  exclude: ["*.tmp"]
)
```

### Timeout Protection

```ruby
require "tree_time"

begin
  TreeTime.latest_mtime("/large/directory",
    timeout_ms: 5000  # 5 second timeout
  )
rescue Timeout::Error
  puts "Operation timed out!"
end
```

### Cache Invalidation

```ruby
require "tree_time"
require "json"

def get_cached_data
  cache_file = ".cache/data.json"
  cache = JSON.parse(File.read(cache_file))

  # Check if source files changed
  current_mtime = TreeTime.latest_mtime("lib/**/*.rb")

  if current_mtime > cache["mtime"].to_i
    # Cache is stale, regenerate
    new_data = generate_data
    File.write(cache_file, JSON.dump({
      mtime: current_mtime.to_s,
      data: new_data
    }))
    return new_data
  end

  cache["data"]
end
```

### Human-Friendly Display

```ruby
require "tree_time"

time = TreeTime.latest_mtime_time("src")
puts "Last modified: #{time.strftime('%Y-%m-%d %H:%M:%S %Z')}"
```

### All Format Variants

```ruby
require "tree_time"

# Nanosecond precision (default)
ns = TreeTime.latest_mtime("src")
puts "Nanoseconds: #{ns}"

# Milliseconds
ms = TreeTime.latest_mtime_ms("src")
puts "Milliseconds: #{ms}"

# Ruby Time object
time = TreeTime.latest_mtime_time("src")
puts "Time: #{time}"

# RFC3339 string
rfc = TreeTime.latest_mtime_rfc3339("src")
puts "RFC3339: #{rfc}"
```

## Building from Source

**Optional** — Only needed if you want to modify the native extension or use an unsupported platform.

Requires Rust toolchain (1.70+) and Ruby 3.1+.

```bash
# Install dependencies
bundle install

# Build the native extension
rake compile

# Run tests
rake spec

# Build the gem
gem build tree_time.gemspec
```

## Performance

tree-time is built with Rust and uses parallel directory traversal for maximum performance. Benchmarks show significant speedups over native Ruby file system operations, especially for large directory trees.

## Development

After checking out the repo, run `bundle install` to install dependencies. Then, run `rake spec` to run the tests. You can also run `bin/console` for an interactive prompt that will allow you to experiment.

To install this gem onto your local machine, run `bundle exec rake install`.

## Contributing

Bug reports and pull requests welcome at [github.com/danenania/tree-time](https://github.com/danenania/tree-time).

## License

The gem is available as open source under the terms of the [MIT License](https://opensource.org/licenses/MIT).

## See Also

- [tree-time-cli](../tree-time-cli/README.md) - Command-line interface
- [tree-time (Node.js)](../tree-time-node/README.md) - Node.js bindings
- [tree-time (Python)](../tree-time-py/README.md) - Python bindings
- [tree-time-core](../tree-time-core) - Core Rust library
