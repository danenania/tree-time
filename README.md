# mstamp

**Fast, cross-language file-tree timestamp aggregation — powered by Rust.**

[![Crates.io](https://img.shields.io/crates/v/mstamp?label=crates.io)](https://crates.io/crates/mstamp)
[![npm](https://img.shields.io/npm/v/mstamp?label=npm)](https://www.npmjs.com/package/mstamp)
[![PyPI](https://img.shields.io/pypi/v/mstamp?label=PyPI)](https://pypi.org/project/mstamp/)
[![Gem](https://img.shields.io/gem/v/mstamp?label=gem)](https://rubygems.org/gems/mstamp)
[![License: MIT](https://img.shields.io/badge/License-MIT-blue.svg)](LICENSE)
[![CI](https://github.com/danenania/mstamp/actions/workflows/ci.yml/badge.svg)](https://github.com/danenania/mstamp/actions/workflows/ci.yml)

## Overview

Knowing when files last changed is critical for cache invalidation, incremental builds, and content freshness checks. But scanning large directory trees for the latest modification time can be slow and error-prone.

**mstamp** solves this with a unified Rust core that provides blazing-fast parallel traversal, wrapped in idiomatic SDKs for Node.js, Python, Ruby, and a simple CLI. One algorithm, consistent behavior, maximum performance across all your tools.

## Quickstart

Choose your path:

| Platform | Installation |
|----------|--------------|
| **CLI** | `curl -LsSf https://raw.githubusercontent.com/danenania/mstamp/main/scripts/install.sh \| sh` |
| **Rust** | `cargo add mstamp` |
| **Node.js** | `npm install mstamp` |
| **Python** | `pip install mstamp` |
| **Ruby** | `gem install mstamp` |

Get the latest modification time for a directory:

```bash
# CLI
mstamp src
```

```rust
// Rust
use mstamp::{latest_mtime, Options};
latest_mtime(&["src"], &Options::default())?;
```

```javascript
// Node.js
import { latestMtime } from "mstamp";
await latestMtime(["src"]);
```

```python
# Python
from mstamp import latest_mtime
latest_mtime(["src"])
```

```ruby
# Ruby
require "mstamp"
Mstamp.latest_mtime(["src"])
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

| Package | Description | Documentation |
|---------|-------------|---------------|
| **[mstamp-cli](mstamp-cli)** | Command-line interface for shell scripts and CI | [README](mstamp-cli/README.md) |
| **[mstamp](mstamp-core)** | Rust library for build systems and tools | [README](mstamp-core/README.md) · [docs.rs](https://docs.rs/mstamp) |
| **[mstamp](mstamp-node)** | Node.js bindings (napi-rs) | [README](mstamp-node/README.md) |
| **[mstamp](mstamp-py)** | Python bindings (PyO3) | [README](mstamp-py/README.md) |
| **[mstamp](mstamp-rb)** | Ruby bindings (Magnus) | [README](mstamp-rb/README.md) |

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

Bug reports and pull requests welcome at [github.com/danenania/mstamp](https://github.com/danenania/mstamp).

## Security

For security issues, please email dane@danenania.com rather than using the public issue tracker.
