# tree-time CLI

Fast, parallel file modification time checking from the command line.

Get the latest modification time across directories, files, or glob patterns with nanosecond precision. Perfect for shell scripts, CI/CD pipelines, and build automation.

## Installation

### Quick Install (Recommended)

```bash
curl -LsSf https://raw.githubusercontent.com/danenania/tree-time/main/scripts/install.sh | sh
```

### Homebrew

```bash
brew install danenania/tap/tree-time-cli
```

### Cargo

```bash
cargo install tree-time-cli
```

### From Release

Download prebuilt binaries for your platform from [GitHub Releases](https://github.com/danenania/tree-time/releases).

Platforms: Linux (x86_64, aarch64), macOS (x86_64, arm64)

## Usage

```bash
tree-time <paths...> [options]
```

Scan one or more paths (directories, files, or glob patterns) and output the latest modification time.

## Options

```
Arguments:
  <PATH>...              One or more directories, files, or glob patterns (required)

Filtering:
  -x, --exclude <GLOB>   Exclude paths matching the given glob patterns (comma-separated)
      --include <GLOB>   Include only paths matching these patterns (comma-separated)
      --gitignore        Respect .gitignore files if present
      --ignore-hidden    Ignore hidden files and dotfiles

Traversal:
  -f, --follow           Follow symbolic links
      --max-depth <N>    Maximum directory depth to traverse
      --threads <N>      Number of worker threads (default: auto)
      --timeout-ms <MS>  Timeout in milliseconds

Output:
      --ms               Output milliseconds since UNIX epoch (integer)
      --date             Output RFC3339 UTC timestamp with nanosecond precision
  -h, --help             Print help
  -V, --version          Print version
```

**Default output:** Nanoseconds since UNIX epoch (integer)

## Examples

### Single Path

Get the latest mtime for a directory:

```bash
tree-time ./src
# Output: 1728345678123456789
```

### Multiple Paths

Scan multiple directories and files:

```bash
tree-time src assets templates package.json
# Output: 1728345678123456789
```

### Filtered Scan

Exclude specific patterns:

```bash
tree-time . --exclude "node_modules/**,*.tmp,*.log"
# Output: 1728345678123456789
```

Respect `.gitignore`:

```bash
tree-time . --gitignore
# Output: 1728345678123456789
```

Include only certain file types:

```bash
tree-time src --include "*.js,*.ts"
# Output: 1728345678123456789
```

### Human-Readable Date

Output RFC3339 timestamp instead of nanoseconds:

```bash
tree-time src --date
# Output: 2024-10-03T18:07:58.123456789Z
```

### Milliseconds

Output milliseconds for easier comparison in scripts:

```bash
tree-time src --ms
# Output: 1728345678123
```

## Output Formats

| Flag | Output | Example |
|------|--------|---------|
| *(default)* | Nanoseconds since UNIX epoch | `1728345678123456789` |
| `--ms` | Milliseconds since UNIX epoch | `1728345678123` |
| `--date` | RFC3339 UTC timestamp | `2024-10-03T18:07:58.123456789Z` |

## Exit Codes

- **0** — Success
- **1** — I/O error or invalid input
- **2** — Invalid parameters or no paths checked
- **124** — Timeout exceeded

## Performance Tips

- Use `--threads=N` to control parallelism for very deep directory trees
- Combine `--gitignore` with `--exclude` to skip large ignored directories (e.g., `node_modules`)
- Set `--max-depth` to limit traversal depth for faster scans
- Use `--timeout-ms` to prevent hanging on network filesystems

## Scripting Examples

### Cache Invalidation

Rebuild only if source files changed since last build:

```bash
LAST_BUILD=$(cat .last_build_time 2>/dev/null || echo 0)
CURRENT=$(tree-time src --ms)

if [[ $CURRENT -gt $LAST_BUILD ]]; then
  echo "Files changed, rebuilding..."
  npm run build
  echo $CURRENT > .last_build_time
else
  echo "No changes, skipping build"
fi
```

### Compare Two Directory Trees

Check if any source file is newer than the output directory:

```bash
SRC_TIME=$(tree-time src)
DIST_TIME=$(tree-time dist)

if [[ $SRC_TIME -gt $DIST_TIME ]]; then
  echo "Source is newer, rebuild needed"
else
  echo "Output is up-to-date"
fi
```

### Conditional CI Job

Skip expensive tests if no code files changed:

```bash
LAST_COMMIT_TIME=$(git log -1 --format=%ct)000000000  # Convert to nanoseconds
CODE_TIME=$(tree-time src tests)

if [[ $CODE_TIME -gt $LAST_COMMIT_TIME ]]; then
  echo "Code changed since last commit, running tests"
  npm test
else
  echo "No code changes, skipping tests"
fi
```

## Troubleshooting

**Permission denied errors:**
- Use `--exclude` to skip directories you don't have permission to read
- Or run with appropriate permissions for the target paths

**Timeout on large directories:**
- Increase `--timeout-ms` or remove the timeout
- Use `--max-depth` to limit traversal depth

**Unexpected files included:**
- Use `--gitignore` to automatically exclude ignored files
- Add specific `--exclude` patterns for additional filtering

## See Also

- [tree-time (Node.js)](../tree-time-node/README.md)
- [tree-time (Python)](../tree-time-py/README.md)
- [tree-time (Ruby)](../tree-time-rb/README.md)
- [tree-time-core (Rust)](../tree-time-core)
