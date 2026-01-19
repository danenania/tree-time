# tree-time

**Fast, cross-language file-tree timestamp aggregation — powered by Rust.**

[![Crates.io](https://img.shields.io/crates/v/tree-time?label=crates.io)](https://crates.io/crates/tree-time)
[![npm](https://img.shields.io/npm/v/tree-time?label=npm)](https://www.npmjs.com/package/tree-time)
[![PyPI](https://img.shields.io/pypi/v/tree-time?label=PyPI)](https://pypi.org/project/tree-time/)
[![Gem](https://img.shields.io/gem/v/tree-time?label=gem)](https://rubygems.org/gems/tree-time)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![CI](https://github.com/danenania/tree-time/actions/workflows/ci.yml/badge.svg)](https://github.com/danenania/tree-time/actions/workflows/ci.yml)

## Overview

Knowing when files last changed is critical for cache invalidation, incremental builds, and content freshness checks. But scanning large directory trees for the latest modification time can be slow and error-prone.

**tree-time** solves this with a unified Rust core that provides blazing-fast parallel traversal, wrapped in idiomatic SDKs for Node.js, Python, Ruby, and a simple CLI. One algorithm, consistent behavior, maximum performance across all your tools.

## Quickstart

Choose your path:

| Platform | Installation |
|----------|--------------|
| **CLI** | `curl -LsSf https://raw.githubusercontent.com/danenania/tree-time/main/scripts/install.sh \| sh` |
| **Rust** | `cargo add tree-time` |
| **Node.js** | `npm install tree-time` |
| **Python** | `pip install tree-time` |
| **Ruby** | `gem install tree-time` |

Get the latest modification time for a directory:

```bash
# CLI
tree-time src
# or: tt src
```

```rust
// Rust
use tree_time::{latest_mtime, Options};
latest_mtime(&["src"], &Options::default())?;
```

```javascript
// Node.js
import { latestMtime } from "tree-time";
await latestMtime("src");
```

```python
# Python
from tree_time import latest_mtime
latest_mtime("src")
```

```ruby
# Ruby
require "tree_time"
TreeTime.latest_mtime("src")
```

## Key Features

- **🧠 Unified core in Rust** — Shared logic across all bindings ensures consistent behavior
- **⚡ Parallel traversal** — Multi-threaded scanning delivers instant results even for large trees
- **🎯 Consistent API** — Same options and output formats (nanoseconds, milliseconds, RFC3339) everywhere
- **🧩 Cross-platform prebuilt binaries** — No Rust toolchain required for CLI, Node, Python, or Ruby
- **🧱 Simple, dependency-free CLI** — Single binary, zero configuration

## Supported Environments

| OS | Architecture | Languages |
|----|--------------|-----------|
| **macOS 13–15** | x86_64, arm64 | Rust, Node.js, Python, Ruby, CLI |
| **Linux (glibc)** | x86_64, aarch64 | Rust, Node.js, Python, Ruby, CLI |
| **Windows** | x86_64 | Node.js (Python/Ruby planned) |

## Packages

| Platform | Description | Documentation |
|----------|-------------|---------------|
| **CLI** | Command-line interface (`tree-time-cli`) | [README](tree-time-cli/README.md) |
| **Rust** | Core library (`tree-time` crate) | [README](tree-time-core/README.md) · [docs.rs](https://docs.rs/tree-time) |
| **Node.js** | JavaScript/TypeScript bindings (`tree-time` on npm) | [README](tree-time-node/README.md) |
| **Python** | Python bindings (`tree-time` on PyPI) | [README](tree-time-py/README.md) |
| **Ruby** | Ruby gem (`tree-time` on RubyGems) | [README](tree-time-rb/README.md) |

## Example Use Cases

- **Cache invalidation in CI** — Rebuild only when source files have actually changed
- **"Rebuild if files changed"** — Compare current timestamp to last build time
- **Static-site build optimization** — Skip regeneration if content hasn't been modified
- **Dataset freshness checks** — Verify data files are up-to-date before processing

## Development

```bash
# Run all tests (Rust, Node, Python, Ruby)
./scripts/test_all.sh

# Test dry-run publishing
./scripts/test_dry_run.sh
```

See [CLAUDE.md](CLAUDE.md) for development guidelines and process documentation.

## License

[MIT](LICENSE)

## Contributing

Bug reports and pull requests welcome at [github.com/danenania/tree-time](https://github.com/danenania/tree-time).

## Security

For security issues, please email dane@danenania.com rather than using the public issue tracker.
