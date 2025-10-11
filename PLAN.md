# mstamp: Build + Publish + Distribution Pipeline - Implementation Plan

## Overview

Implement a complete, reproducible, minimal pipeline for building, testing, publishing, and distributing all mstamp deliverables across multiple platforms and languages.

---

## Phase 1: Project Foundation ✅ COMPLETE

### 1.1 Workspace Setup ✅
- ✅ Create root `Cargo.toml` workspace manifest
- ✅ Configure workspace members (core, CLI, node, py)
- ✅ Exclude `mstamp-rb` (built via bundle/rake, not cargo)
- ✅ Add cargo-dist configuration for cross-platform builds
- ✅ Verify workspace builds: `cargo check --workspace`

### 1.2 Ruby Gem Independence ✅
- ✅ Add empty `[workspace]` to `mstamp-rb/Cargo.toml`
- ✅ Verify gem builds via `bundle exec rake compile`
- ✅ Confirm gem loads and exports methods

### 1.3 Metadata Updates ✅
- ✅ Update author metadata across all packages
- ✅ Update repository URLs to `https://github.com/danenania/mstamp`
- ✅ Commit: "Complete Phase 1: Project foundation"

### 1.4 Process Documentation ✅
- ✅ Create `CLAUDE.md` with development guidelines
- ✅ Add commit discipline section
- ✅ Add testing philosophy (never bypass failing tests)
- ✅ Add project documentation section (PLAN.md, LOG.md)

**Phase 1 Deliverables:** Workspace configured, all packages have correct metadata, Ruby gem builds independently, process guidelines documented.

---

## Phase 2: Build & Test Scripts ⚠️ GATE: test_all.sh must pass

### 2.1 Build Scripts 🔄
- 🔄 Create `scripts/` directory structure
- ⏳ Create `scripts/build_core.sh` - fmt, clippy, test for mstamp-core
- ⏳ Create `scripts/build_cli.sh` - build + smoke test CLI binary
- ⏳ Create `scripts/test_all.sh` - orchestrate all builds (Rust/npm/Python/Ruby)

### 2.2 Testing Gate ⚠️
- ⏳ Run `./scripts/test_all.sh`
- ⏳ Fix any failing tests (max 2-3 attempts, then stop and report)
- ⏳ **GATE:** All tests must pass before proceeding
- ⏳ Commit: "Complete Phase 2: Build and test scripts passing"

**Phase 2 Deliverables:** All build scripts created, `test_all.sh` passes for all components.

---

## Phase 3: Dry-Run Publish Scripts ⚠️ GATE: all dry-runs must pass

### 3.1 Publish Scripts
- ⏳ Create `scripts/publish_crates.sh` - publish mstamp-core with `--dry-run`
- ⏳ Create `scripts/publish_npm.sh` - npm publish with `--dry-run`
- ⏳ Create `scripts/publish_pypi.sh` - maturin build + twine check
- ⏳ Create `scripts/publish_ruby.sh` - gem build + inspect (dry-run)

### 3.2 Dry-Run Verification
- ⏳ Create `scripts/test_dry_run.sh` - run all publish scripts in dry-run mode
- ⏳ Verify all scripts print expected output (version, file size, metadata)
- ⏳ **GATE:** All dry-run tests must pass (no actual uploads)
- ⏳ Commit: "Complete Phase 3: Publish scripts with dry-run validation"

**Phase 3 Deliverables:** All publish scripts validated via dry-run, no network uploads.

---

## Phase 4: CLI Distribution via cargo-dist

### 4.1 Binary Build Configuration
- ⏳ Finalize cargo-dist configuration in workspace `Cargo.toml`
- ⏳ Set targets: linux (x86_64, aarch64), macOS (x86_64, aarch64)
- ⏳ Configure GitHub releases and Homebrew tap integration

### 4.2 Build Scripts
- ⏳ Create `scripts/build_binaries.sh` - wrapper for `cargo dist build`
- ⏳ Test local binary builds (no upload)
- ⏳ Verify binaries for each platform are created

### 4.3 Release Automation
- ⏳ Create `scripts/release_cli.sh` - GitHub release + Homebrew tap update
- ⏳ Configure to run on tag push (`v*`)
- ⏳ Commit: "Complete Phase 4: CLI distribution via cargo-dist"

**Phase 4 Deliverables:** Cross-platform binaries build successfully, release script ready.

---

## Phase 5: Curl-Based Installer

### 5.1 Installer Script
- ⏳ Create `scripts/install.sh` adapted from plandex installer
- ⏳ Auto-detect OS/arch (Linux, macOS, FreeBSD)
- ⏳ Handle Docker, WSL, and sudo cases
- ⏳ Download from GitHub releases
- ⏳ Install to `/usr/local/bin/mstamp`

### 5.2 Testing
- ⏳ Test installer logic locally (without actual download)
- ⏳ Verify error handling for unsupported platforms
- ⏳ Commit: "Complete Phase 5: Curl-based installer script"

**Phase 5 Deliverables:** Installer script ready for public use.

---

## Phase 6: GitHub Actions CI/CD

### 6.1 CI Workflow
- ⏳ Create `.github/workflows/ci.yml`
- ⏳ Run on: PR and push to main
- ⏳ Setup: Rust, Node, Python, Ruby
- ⏳ Execute: `./scripts/test_all.sh`

### 6.2 Release Workflow
- ⏳ Create `.github/workflows/release.yml`
- ⏳ Trigger: tag push (`v*`)
- ⏳ Jobs:
  - Publish mstamp-core to crates.io
  - Release CLI binaries via cargo-dist
  - Publish npm package
  - Publish Python package to PyPI
  - Publish Ruby gem to RubyGems
- ⏳ Set required secrets: `CARGO_REGISTRY_TOKEN`, `NPM_TOKEN`, `PYPI_TOKEN`, `RUBYGEMS_API_KEY`

### 6.3 Final Verification
- ⏳ Test CI workflow on PR
- ⏳ Create test tag to verify release workflow (dry-run mode)
- ⏳ Commit: "Complete Phase 6: CI/CD workflows"

**Phase 6 Deliverables:** Full CI/CD pipeline operational, ready for production releases.

---

## Key Decision: Ruby Gem Build Strategy

**Decision:** Keep `mstamp-rb` outside the Rust workspace, build via `bundle exec rake`.

**Reason:** `magnus 0.8.2` + recent `rb-sys` versions have compatibility issues in Cargo's workspace resolver. The gem builds cleanly via Ruby's native toolchain.

**Implementation:**
- Root `Cargo.toml` excludes `mstamp-rb`
- `mstamp-rb/Cargo.toml` has empty `[workspace]` declaration
- CI/CD has separate job for Ruby gem build/publish

---

## Notes

- **Scope Discipline:** Do ONLY what is specified in each phase/step. No freelancing, no "improvements" to working code. See CLAUDE.md for details.
- **Testing Gates:** Never proceed past Phase 2 or Phase 3 gates until tests pass
- **Commit Strategy:** Commit at phase boundaries and logical save points
- **Error Handling:** Stop after 2-3 failed attempts, write problem report
- **Ideas File:** Suggestions for future improvements go in IDEAS.md, not into the codebase
- **Homebrew Tap:** TBD - placeholder for now, will be configured in Phase 4
