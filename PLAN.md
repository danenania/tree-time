# tree-time: Build + Publish + Distribution Pipeline - Implementation Plan

## Overview

Implement a complete, reproducible, minimal pipeline for building, testing, publishing, and distributing all tree-time deliverables across multiple platforms and languages.

---

## Phase 1: Project Foundation ✅ COMPLETE

### 1.1 Workspace Setup ✅
- ✅ Create root `Cargo.toml` workspace manifest
- ✅ Configure workspace members (core, CLI, node, py)
- ✅ Exclude `tree-time-rb` (built via bundle/rake, not cargo)
- ✅ Add cargo-dist configuration for cross-platform builds
- ✅ Verify workspace builds: `cargo check --workspace`

### 1.2 Ruby Gem Independence ✅
- ✅ Add empty `[workspace]` to `tree-time-rb/Cargo.toml`
- ✅ Verify gem builds via `bundle exec rake compile`
- ✅ Confirm gem loads and exports methods

### 1.3 Metadata Updates ✅
- ✅ Update author metadata across all packages
- ✅ Update repository URLs to `https://github.com/danenania/tree-time`
- ✅ Commit: "Complete Phase 1: Project foundation"

### 1.4 Process Documentation ✅
- ✅ Create `CLAUDE.md` with development guidelines
- ✅ Add commit discipline section
- ✅ Add testing philosophy (never bypass failing tests)
- ✅ Add project documentation section (PLAN.md, LOG.md)

**Phase 1 Deliverables:** Workspace configured, all packages have correct metadata, Ruby gem builds independently, process guidelines documented.

---

## Phase 2: Build & Test Scripts ✅ COMPLETE

### 2.1 Build Scripts ✅
- ✅ Create `scripts/` directory structure
- ✅ Create `scripts/build_core.sh` - fmt, clippy (non-blocking), test for tree-time-core
- ✅ Create `scripts/build_cli.sh` - build + smoke test CLI binary
- ✅ Create `scripts/test_all.sh` - orchestrate all builds (Rust/npm/Python/Ruby)

### 2.2 Testing Gate ✅
- ✅ Run `./scripts/test_all.sh`
- ✅ Fix any failing tests (max 2-3 attempts, then stop and report)
- ✅ **GATE:** All tests must pass before proceeding
- ✅ Commit: "Complete Phase 2: Build and test scripts passing"

**Phase 2 Deliverables:** All build scripts created, `test_all.sh` passes for all components.

---

## Phase 3: Dry-Run Publish Scripts ✅ COMPLETE

### 3.1 Publish Scripts ✅
- ✅ Create `scripts/publish_crates.sh` - publish tree-time-core with `--dry-run`
- ✅ Create `scripts/publish_npm.sh` - npm publish with `--dry-run`
- ✅ Create `scripts/publish_pypi.sh` - maturin build + twine check
- ✅ Create `scripts/publish_ruby.sh` - gem build + inspect (dry-run)

### 3.2 Dry-Run Verification ✅
- ✅ Create `scripts/test_dry_run.sh` - run all publish scripts in dry-run mode
- ✅ Verify all scripts print expected output (version, file size, metadata)
- ✅ **GATE:** All dry-run tests must pass (no actual uploads)
- ✅ Commit: "Complete Phase 3: Publish scripts with dry-run validation"

**Phase 3 Deliverables:** All publish scripts validated via dry-run, no network uploads.

---

## Phase 4: CLI Distribution via cargo-dist ✅ COMPLETE

### 4.1 Binary Build Configuration ✅
- ✅ Finalize cargo-dist configuration in workspace `Cargo.toml`
- ✅ Set targets: linux (x86_64, aarch64), macOS (x86_64, aarch64)
- ✅ Configure GitHub releases and Homebrew tap integration

### 4.2 Build Scripts ✅
- ✅ Create `scripts/build_binaries.sh` - wrapper for `cargo dist build`
- ✅ Test local binary builds (no upload)
- ✅ Verify binaries for each platform are created

### 4.3 Release Automation ✅
- ✅ Create `scripts/release_cli.sh` - GitHub release + Homebrew tap update
- ✅ Configure to run on tag push (`v*`)
- ✅ Commit: "Complete Phase 4: CLI distribution via cargo-dist"

**Phase 4 Deliverables:** Cross-platform binaries build successfully, release script ready.

---

## Phase 5: Curl-Based Installer ✅ COMPLETE

### 5.1 Installer Script ✅
- ✅ Create `scripts/install.sh` adapted from plandex installer
- ✅ Auto-detect OS/arch (Linux, macOS, FreeBSD)
- ✅ Handle Docker, WSL, and sudo cases
- ✅ Download from GitHub releases
- ✅ Install to `/usr/local/bin/tree-time`

### 5.2 Testing ✅
- ✅ Test installer logic locally (without actual download)
- ✅ Verify error handling for unsupported platforms
- ✅ Commit: "Complete Phase 5: Curl-based installer script"

**Phase 5 Deliverables:** Installer script ready for public use.

---

## Phase 6: GitHub Actions CI/CD ✅ COMPLETE

### 6.1 CI Workflow ✅
- ✅ Create `.github/workflows/ci.yml`
- ✅ Run on: PR and push to main
- ✅ Setup: Rust, Node, Python, Ruby
- ✅ Execute: `./scripts/test_all.sh`

### 6.2 Release Workflow ✅
- ✅ Enhance `.github/workflows/release.yml` (from cargo-dist)
- ✅ Trigger: tag push (`v*`)
- ✅ Jobs:
  - Publish tree-time-core to crates.io
  - Release CLI binaries via cargo-dist
  - Publish npm package
  - Publish Python package to PyPI
  - Publish Ruby gem to RubyGems
- ✅ Set required secrets: `CARGO_REGISTRY_TOKEN`, `NPM_TOKEN`, `PYPI_API_TOKEN`, `RUBYGEMS_API_KEY`

### 6.3 Staging Workflow ✅
- ✅ Create `.github/workflows/staging.yml` for manual draft release testing
- ✅ Trigger: workflow_dispatch with version input
- ✅ Matrix: ubuntu, macos with all target platforms
- ✅ Creates draft GitHub release with all artifacts

### 6.4 Verification
- ⏸️ Test CI workflow on PR (requires push to GitHub)
- ⏸️ Test staging workflow (requires GitHub Actions environment)
- ⏸️ Create production tag to trigger release (future)

**Phase 6 Deliverables:** Full CI/CD pipeline operational, ready for production releases.

---

## Phase 7: Prebuilt Language Bindings ✅ COMPLETE

**Goal:** Enable users to install tree-time without a Rust toolchain via `pip install tree-time`, `gem install tree-time`, and `npm install tree-time` on all major platforms.

**Success Criteria:**
- Python: Works on macOS (arm64/x86_64), Linux (arm64/x86_64) without Rust
- Ruby: Works on macOS (arm64/x86_64), Linux (x86_64) without dev tools
- Node.js: Works on macOS (arm64/x86_64), Linux (arm64/x86_64), Windows (x86_64) without Rust

### 7.1 Python Wheels via maturin-action ✅
- ✅ Replace `publish-pypi` job in `release.yml` with maturin-action matrix
- ✅ Build wheels for:
  - macOS: x86_64 (macos-13), aarch64 (macos-14)
  - Linux: x86_64, aarch64 (manylinux_2_17)
  - Optional: musllinux for Alpine
- ✅ Python versions: 3.9, 3.10, 3.11, 3.12
- ✅ Update `pyproject.toml` (add authors, update requires-python)
- ✅ Add `build-python-wheels` job to `staging.yml`
- ✅ Add `test-python-wheels` smoke test to `staging.yml`
- ✅ Update `scripts/publish_pypi.sh` with comment about CI usage
- ⏸️ **GATE:** Staging workflow produces wheels for all platforms, smoke tests pass (requires GitHub Actions)
- ✅ Commit: "Complete Phase 7.1: Python prebuilt wheels via maturin-action"

### 7.2 Ruby Native Gems via rake-compiler-dock ✅
- ✅ Update `Rakefile` with cross-compilation tasks
- ✅ Configure platforms: x86_64-linux, aarch64-linux, arm64-darwin, x86_64-darwin
- ✅ Create `scripts/rb_build_gems.sh` for Docker-based cross-compilation
- ✅ Create `scripts/rb_build_one.sh` for local host-platform builds
- ✅ Replace `publish-rubygems` job in `release.yml` with matrix build
- ✅ Use rake-compiler-dock for cross-compilation:
  - x86_64-linux, aarch64-linux (Docker + QEMU on ubuntu-latest)
  - arm64-darwin (native on macos-14)
  - x86_64-darwin (native on macos-13)
- ✅ Add `build-ruby-gems-linux` and `build-ruby-gems-macos` jobs to `staging.yml`
- ✅ Add `test-ruby-gems` smoke test to `staging.yml`
- ✅ Update `scripts/publish_ruby.sh` with comment about CI usage
- ⏸️ **GATE:** Staging workflow produces native gems for all platforms, smoke tests pass (requires GitHub Actions)
- ✅ Commit: "Complete Phase 7.2: Ruby native gems via rake-compiler-dock"

### 7.3 Node.js Prebuilt Binaries via napi-rs ✅
- ✅ Update `package.json` with napi-rs prebuild configuration (added aarch64-unknown-linux-gnu)
- ✅ Replace `publish-npm` job in `release.yml` with matrix build
- ✅ Build prebuilt binaries for:
  - macOS: x86_64-apple-darwin (macos-13), aarch64-apple-darwin (macos-14)
  - Linux: x86_64-unknown-linux-gnu (native), aarch64-unknown-linux-gnu (cross-compile)
  - Windows: x86_64-pc-windows-msvc (windows-latest)
- ✅ Add `build-node-prebuilds` and `build-node-prebuilds-linux-aarch64` jobs to `staging.yml`
- ✅ Add `test-node-packages` smoke test to `staging.yml` (tests on ubuntu, macos, windows)
- ✅ Update `scripts/publish_npm.sh` with comment about CI usage
- ⏸️ **GATE:** Staging workflow produces prebuilt binaries for all platforms, smoke tests pass (requires GitHub Actions)
- ✅ Commit: "Complete Phase 7.3: Node.js prebuilt binaries via napi-rs"

### 7.4 Unified Validation ✅
- ✅ Add `install-smoke-tests` job to `staging.yml`
- ✅ Matrix test across ubuntu-latest, macos-latest (Windows skipped - Ruby not supported)
- ✅ Test all three language bindings install and work together without compilers
- ✅ Staging draft release notes already updated with all prebuilt artifacts
- ✅ Generate test summary artifact (smoke-test-summary-{os}.txt)
- ⏸️ **GATE:** All smoke tests pass on all platforms (requires GitHub Actions)
- ✅ Commit: "Complete Phase 7: Prebuilt packages for all language bindings"

**Phase 7 Deliverables:**
- Python wheels for 4 platforms × 4 Python versions
- Ruby native gems for 3 platforms
- Node.js prebuilt binaries for 5 platforms
- Complete smoke test suite validating no-compile installation
- Draft releases include all prebuilt artifacts

**Key Technology Choices:**
- **maturin-action:** Official PyO3 GitHub Action, handles manylinux, supports all major platforms
- **rake-compiler-dock:** Ruby ecosystem standard for cross-compilation, Docker-based isolation
- **napi-rs action:** Official napi-rs tooling, handles Windows + cross-compilation seamlessly

---

## Key Decision: Ruby Gem Build Strategy

**Decision:** Keep `tree-time-rb` outside the Rust workspace, build via `bundle exec rake`.

**Reason:** `magnus 0.8.2` + recent `rb-sys` versions have compatibility issues in Cargo's workspace resolver. The gem builds cleanly via Ruby's native toolchain.

**Implementation:**
- Root `Cargo.toml` excludes `tree-time-rb`
- `tree-time-rb/Cargo.toml` has empty `[workspace]` declaration
- CI/CD has separate job for Ruby gem build/publish

---

## CI/CD Testing Strategy

### Tool Installation Philosophy

**Workflows install tools, scripts verify them:**
- Tools (cargo-dist, Node/npm, Python/maturin/twine, Ruby/bundler) are installed in GitHub Actions workflows using official setup actions
- Scripts remain "pure" - they check for required tools and fail fast with helpful messages if missing
- Local devs use their own environments or follow setup docs

**Why this split works:**
- **Reproducibility:** Workflows define exact toolchains; scripts stay deterministic
- **Safety:** No surprise installations on developer machines
- **Portability:** Devs use their own setup; CI remains standardized
- **Debuggability:** Version control is centralized in workflows

### Local CI Testing with `act`

**Use act for fast local feedback (70-85% parity):**

```bash
# Run CI locally on Linux
act pull_request -P ubuntu-22.04=catthehacker/ubuntu:act-22.04

# Run workflow_dispatch jobs
act workflow_dispatch -j ci
```

**What works well:**
- Linux jobs, matrix builds
- Official setup actions (setup-node/python/ruby/rust)
- Build/test/dry-run publish scripts
- cargo-dist planning and Linux builds

**What doesn't:**
- macOS/Windows runners (act only runs Linux)
- Real artifact uploads and release creation
- Some GitHub-specific auth/features

**Recommendation:** Use act for fast PR validation, then use staging release on real GH runners for final end-to-end validation.

### Smoke Tests (Release Mimic)

**In CI workflow, run dry-run publishes:**
- `cargo publish --dry-run` - validates crate metadata
- `cargo dist plan` - validates release plan
- `cargo dist build --artifacts=local` - native platform only
- (Future) `npm pack`, `twine check`, `gem build` - for language bindings

**These catch packaging issues without uploading anything.**

### Staging (Draft) Release Path

**workflow_dispatch job for end-to-end validation:**
- Runs on real GH runners (Linux + macOS matrix)
- Builds all platform artifacts via cargo-dist
- Creates **Draft GitHub Release** with artifacts
- No registry publishes (crates.io, npm, PyPI, RubyGems)

**This validates:**
- Multi-OS builds work correctly
- Release artifacts are generated properly
- GitHub Release creation works
- No surprises when doing real release

**To trigger:** Manually run the staging workflow from GitHub Actions UI

### Phase 6 Implementation Plan

When implementing Phase 6 CI/CD workflows:

1. **`.github/workflows/ci.yml`:**
   - Install: Rust (via dtolnay/rust-toolchain), cargo-dist (via installer)
   - Run: `./scripts/build_core.sh`, `./scripts/build_cli.sh`, `./scripts/build_binaries.sh`
   - Run: `./scripts/publish_crates.sh --dry-run`
   - Upload: CLI binary artifact

2. **`.github/workflows/staging.yml`:**
   - Trigger: `workflow_dispatch`
   - Matrix: ubuntu-latest, macos-latest
   - Steps: cargo-dist plan + build, create draft release
   - No registry publishes

3. **`.github/workflows/release.yml`:** (already exists from cargo-dist)
   - Keep cargo-dist release flow as-is
   - Add future jobs for npm/PyPI/RubyGems publishes

4. **Secrets required** (Phase 6):
   - `CARGO_REGISTRY_TOKEN` - crates.io
   - `NPM_TOKEN` - npm registry
   - `PYPI_API_TOKEN` - PyPI
   - `RUBYGEMS_API_KEY` - RubyGems

---

## Notes

- **Scope Discipline:** Do ONLY what is specified in each phase/step. No freelancing, no "improvements" to working code. See CLAUDE.md for details.
- **Testing Gates:** Never proceed past Phase 2 or Phase 3 gates until tests pass
- **Commit Strategy:** Commit at phase boundaries and logical save points
- **Error Handling:** Stop after 2-3 failed attempts, write problem report
- **Ideas File:** Suggestions for future improvements go in IDEAS.md, not into the codebase
- **Homebrew Tap:** TBD - placeholder for now, will be configured in Phase 4
