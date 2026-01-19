# tree-time

Fast, parallel file modification time checking for Node.js, built with Rust.

Get the latest modification time across directories, files, or glob patterns with nanosecond precision. Perfect for cache invalidation, build systems, and file watching.

## Features

- **Nanosecond precision** - Default BigInt output provides maximum accuracy
- **Blazing fast** - Parallel Rust implementation via napi-rs
- **Glob support** - Check multiple paths and patterns at once
- **Gitignore aware** - Optionally respect .gitignore rules
- **Cross-platform** - Works on macOS, Linux, and Windows
- **TypeScript support** - Full type definitions included

## Installation

```bash
npm install tree-time
```

**Prebuilt binaries included** — No Rust toolchain required. Native modules are provided for:
- macOS (x86_64, arm64)
- Linux (x86_64, aarch64)
- Windows (x86_64)

## Quick Start

```javascript
import { latestMtime } from "tree-time";

// Get latest mtime as nanoseconds (BigInt)
const ns = await latestMtime("src", "package.json");
console.log(ns); // 1728345678123456789n
```

## API

### `latestMtime(...paths, options?)`

Returns the latest modification time as **nanoseconds** since UNIX epoch (as BigInt).

This is the default and canonical form - provides maximum precision for cache invalidation.

```javascript
const ns = await latestMtime("src", "package.json");
console.log(ns); // 1728345678123456789n
```

### `latestMtimeMs(...paths, options?)`

Returns the latest modification time as **milliseconds** since UNIX epoch (as number).

Truncated (not rounded) for consistency.

```javascript
const ms = await latestMtimeMs("src");
console.log(ms); // 1728345678123
```

### `latestMtimeRfc3339(...paths, options?)`

Returns the latest modification time as an **RFC3339 UTC timestamp** string with nanosecond precision.

```javascript
const timestamp = await latestMtimeRfc3339(".");
console.log(timestamp); // "2024-10-03T18:07:58.123456789Z"
```

### `latestMtimeDate(...paths, options?)`

Returns the latest modification time as a **JavaScript Date** object.

Note: Date precision is limited to milliseconds.

```javascript
const date = await latestMtimeDate("src", "tests");
console.log(date.toISOString());
```

## Options

All functions accept an optional `options` object:

```typescript
interface TreeTimeOptions {
  exclude?: string[];        // Exclude paths matching these glob patterns
  include?: string[];        // Include only paths matching these patterns
  followSymlinks?: boolean;  // Follow symbolic links (default: false)
  gitignore?: boolean;       // Respect .gitignore files (default: false)
  ignoreHidden?: boolean;    // Ignore hidden files/dotfiles (default: false)
  maxDepth?: number;         // Maximum directory depth to traverse
  threads?: number;          // Number of worker threads (auto if omitted)
  timeoutMs?: number;        // Timeout in milliseconds
  cwd?: string;              // Working directory for relative paths
}
```

### Example with Options

```javascript
const ns = await latestMtime("src", "tests", {
  exclude: ["*.tmp", "*.log"],
  gitignore: true,
  threads: 4,
  maxDepth: 5
});
```

## Error Handling

All functions return Promises that reject with standard JavaScript Error objects:

```javascript
try {
  await latestMtime();
} catch (e) {
  console.error(e.message); // "no paths were checked"
}
```

Common error messages:
- `"no paths were checked"` - No valid paths provided or matched
- `"timeout"` - Operation exceeded timeout limit
- `"invalid glob pattern ..."` - Malformed glob pattern
- `"invalid parameters: ..."` - Invalid configuration

## Examples

### Basic Usage

```javascript
import { latestMtime } from "tree-time";

const ns = await latestMtime("src");
console.log(`Latest mtime: ${ns}ns`);
```

### Multiple Paths

```javascript
const ns = await latestMtime(
  "src/**/*.js",
  "tests/**/*.js",
  "package.json"
);
```

### With Gitignore Support

```javascript
const ns = await latestMtime(".", {
  gitignore: true,
  exclude: ["*.tmp"]
});
```

### Timeout Protection

```javascript
try {
  await latestMtime("/large/directory", {
    timeoutMs: 5000  // 5 second timeout
  });
} catch (err) {
  if (err.message === "timeout") {
    console.error("Operation timed out!");
  }
}
```

### Cache Invalidation

```javascript
import { latestMtime } from "tree-time";
import { readFile, writeFile } from "fs/promises";

async function getCachedData() {
  const cacheFile = ".cache/data.json";
  const cache = JSON.parse(await readFile(cacheFile, "utf8"));

  // Check if source files changed
  const currentMtime = await latestMtime("src/**/*.js");

  if (currentMtime > BigInt(cache.mtime)) {
    // Cache is stale, regenerate
    const newData = await generateData();
    await writeFile(cacheFile, JSON.stringify({
      mtime: currentMtime.toString(),
      data: newData
    }));
    return newData;
  }

  return cache.data;
}
```

## Building from Source

**Optional** — Only needed if you want to modify the native module or use an unsupported platform.

Requires Rust toolchain (1.70+) and Node.js 16+.

```bash
# Install dependencies
npm install

# Build the native module
npm run build

# Run tests
npm test
```

## Performance

tree-time is built with Rust and uses parallel directory traversal for maximum performance. Benchmarks show significant speedups over native Node.js file system operations, especially for large directory trees.

## License

MIT

## See Also

- [tree-time-cli](../tree-time-cli/README.md) - Command-line interface
- [tree-time (Python)](../tree-time-py/README.md) - Python bindings
- [tree-time (Ruby)](../tree-time-rb/README.md) - Ruby bindings
- [tree-time-core](../tree-time-core) - Core Rust library
