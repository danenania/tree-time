# mstamp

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
gem install mstamp
```

Or add to your Gemfile:

```ruby
gem 'mstamp'
```

**Native gems included** — No Rust toolchain or build tools required. Platform-specific gems are provided for:
- macOS (x86_64, arm64)
- Linux (x86_64, aarch64)

## Quick Start

```ruby
require "mstamp"

# Get latest mtime as nanoseconds (Integer)
ns = Mstamp.latest_mtime(["src", "Gemfile"])
puts ns  # 1728345678123456789
```

## API

### `Mstamp.latest_mtime(paths, options = {})`

Returns the latest modification time as **nanoseconds** since UNIX epoch (as Integer).

This is the default and canonical form - provides maximum precision for cache invalidation.

```ruby
require "mstamp"

ns = Mstamp.latest_mtime(["src", "Gemfile"])
puts ns  # 1728345678123456789
```

### `Mstamp.latest_mtime_ms(paths, options = {})`

Returns the latest modification time as **milliseconds** since UNIX epoch (as Integer).

Truncated (not rounded) for consistency.

```ruby
require "mstamp"

ms = Mstamp.latest_mtime_ms(["src"])
puts ms  # 1728345678123
```

### `Mstamp.latest_mtime_time(paths, options = {})`

Returns the latest modification time as a **Time** object (UTC).

Precision truncated to microseconds per Ruby's Time limitation.

```ruby
require "mstamp"

time = Mstamp.latest_mtime_time(["src", "spec"])
puts time.iso8601  # 2024-10-03T18:07:58Z
```

### `Mstamp.latest_mtime_rfc3339(paths, options = {})`

Returns the latest modification time as an **RFC3339 UTC timestamp** string with nanosecond precision.

```ruby
require "mstamp"

timestamp = Mstamp.latest_mtime_rfc3339(["."])
puts timestamp  # "2024-10-03T18:07:58.123456789Z"
```

## Options

All functions accept an optional `options` hash:

```ruby
{
  exclude: ["*.tmp", "*.log"],       # Exclude paths matching these glob patterns
  include: ["*.rb", "*.rs"],         # Include only paths matching these patterns
  follow_symlinks: true,             # Follow symbolic links (default: false)
  gitignore: true,                   # Respect .gitignore files (default: false)
  ignore_hidden: true,               # Ignore hidden files/dotfiles (default: false)
  max_depth: 5,                      # Maximum directory depth to traverse
  threads: 4,                        # Number of worker threads (auto if omitted)
  timeout_ms: 5000,                  # Timeout in milliseconds
  cwd: "/project"                    # Working directory for relative paths
}
```

### Example with Options

```ruby
require "mstamp"

ns = Mstamp.latest_mtime(["src", "spec"], {
  exclude: ["*.tmp", "*.log"],
  gitignore: true,
  threads: 4,
  max_depth: 5
})
```

## Error Handling

All functions raise standard Ruby exceptions:

```ruby
require "mstamp"

begin
  Mstamp.latest_mtime([])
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
require "mstamp"

ns = Mstamp.latest_mtime(["src"])
puts "Latest mtime: #{ns} ns"
```

### Multiple Paths

```ruby
require "mstamp"

ns = Mstamp.latest_mtime([
  "lib/**/*.rb",
  "spec/**/*.rb",
  "Gemfile"
])
```

### With Gitignore Support

```ruby
require "mstamp"

ns = Mstamp.latest_mtime(["."], {
  gitignore: true,
  exclude: ["*.tmp"]
})
```

### Timeout Protection

```ruby
require "mstamp"

begin
  Mstamp.latest_mtime(["/large/directory"], {
    timeout_ms: 5000  # 5 second timeout
  })
rescue Timeout::Error
  puts "Operation timed out!"
end
```

### Cache Invalidation

```ruby
require "mstamp"
require "json"

def get_cached_data
  cache_file = ".cache/data.json"
  cache = JSON.parse(File.read(cache_file))

  # Check if source files changed
  current_mtime = Mstamp.latest_mtime(["lib/**/*.rb"])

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
require "mstamp"

time = Mstamp.latest_mtime_time(["src"])
puts "Last modified: #{time.strftime('%Y-%m-%d %H:%M:%S %Z')}"
```

### All Format Variants

```ruby
require "mstamp"

# Nanosecond precision (default)
ns = Mstamp.latest_mtime(["src"])
puts "Nanoseconds: #{ns}"

# Milliseconds
ms = Mstamp.latest_mtime_ms(["src"])
puts "Milliseconds: #{ms}"

# Ruby Time object
time = Mstamp.latest_mtime_time(["src"])
puts "Time: #{time}"

# RFC3339 string
rfc = Mstamp.latest_mtime_rfc3339(["src"])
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
gem build mstamp.gemspec
```

## Performance

mstamp is built with Rust and uses parallel directory traversal for maximum performance. Benchmarks show significant speedups over native Ruby file system operations, especially for large directory trees.

## Development

After checking out the repo, run `bundle install` to install dependencies. Then, run `rake spec` to run the tests. You can also run `bin/console` for an interactive prompt that will allow you to experiment.

To install this gem onto your local machine, run `bundle exec rake install`.

## Contributing

Bug reports and pull requests welcome at [github.com/danenania/mstamp](https://github.com/danenania/mstamp).

## License

The gem is available as open source under the terms of the [MIT License](https://opensource.org/licenses/MIT).

## See Also

- [mstamp-cli](../mstamp-cli/README.md) - Command-line interface
- [mstamp (Node.js)](../mstamp-node/README.md) - Node.js bindings
- [mstamp (Python)](../mstamp-py/README.md) - Python bindings
- [mstamp-core](../mstamp-core) - Core Rust library
