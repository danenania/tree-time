# mstamp Development Log

## Session 1: 2025-10-10

### Phase 1: Project Foundation

**Started:** Setup workspace configuration for multi-language build pipeline

#### Workspace Configuration Attempt #1
- Created root `Cargo.toml` with workspace members including `mstamp-rb`
- Added cargo-dist configuration
- **Issue:** Encountered Ruby gem build failures

#### Problem: magnus/rb-sys Compatibility
**Error:** `magnus 0.8.2` incompatible with recent `rb-sys` versions
- Tried pinning `rb-sys = "=0.9.113"` → Missing `RUBY_DEBUG` constant
- Tried pinning `rb-sys = "=0.9.117"` → Missing `RUBY_T_MOVED` enum variant
- Tried letting magnus choose rb-sys version → Still failed
- Changed Ruby gem to `edition = "2021"` → Still failed

**Key Finding:** Ruby gem builds successfully via `bundle exec rake compile` but fails via `cargo check --workspace`

**Resolution:** Keep Ruby gem separate from workspace
1. Removed `mstamp-rb` from workspace members
2. Added `exclude = ["mstamp-rb"]` to root `Cargo.toml`
3. Added empty `[workspace]` declaration to `mstamp-rb/Cargo.toml`
4. Ruby gem now builds independently via bundle/rake

#### Process Guidelines
- Created `CLAUDE.md` with development guidelines
- Added commit discipline section
- Added testing philosophy (never bypass failing tests)
- Added project documentation guidelines (PLAN.md, LOG.md)

#### Metadata Updates
- Updated author to "Dane Schneider" across all packages
- Updated repository URLs to `https://github.com/danenania/mstamp`
- Verified workspace builds: `cargo check --workspace` ✅
- Verified Ruby gem builds: `bundle exec rake compile` ✅

#### Commits
1. `7acbaaf` - Setup workspace configuration with Rust-only members
   - Root Cargo.toml with workspace
   - cargo-dist configuration
   - Ruby gem independence
   - CLAUDE.md guidelines

2. `02611db` - Complete Phase 1: Project foundation
   - Metadata updates across all packages
   - Phase 1 deliverables complete

**Phase 1: ✅ COMPLETE**

---

### Phase 2: Build & Test Scripts

**Status:** 🔄 In Progress

**Next Steps:**
- Create `scripts/` directory
- Create `scripts/build_core.sh`
- Create `scripts/build_cli.sh`
- Create `scripts/test_all.sh`
- Run test_all.sh and verify all tests pass (GATE)

---

## Key Decisions

### Ruby Gem Build Strategy
**Decision:** Build Ruby gem outside Cargo workspace via bundle/rake

**Rationale:**
- `magnus 0.8.2` has compatibility issues with recent `rb-sys` in workspace resolver
- Gem builds cleanly via Ruby's native toolchain
- Reduces complexity and maintenance burden
- CI will have separate job for Ruby gem

**Trade-offs:**
- Pro: Gem builds reliably
- Pro: Follows Ruby ecosystem conventions
- Con: Not unified with other Rust builds
- Con: Requires separate CI job

---

## Lessons Learned

1. **Stop When Stuck:** After 3-4 failed attempts at fixing magnus/rb-sys compatibility, stopped and wrote problem report. This led to correct solution (separate build).

2. **Save Points:** Should have committed before running `git clean -xdf` to avoid losing CLAUDE.md and Cargo.toml. Recreated them successfully but lesson learned.

3. **Test Early:** Testing both `cargo check --workspace` and `bundle exec rake compile` separately revealed the issue was workspace resolution, not the code itself.

4. **Document Decisions:** Recording the Ruby gem build strategy decision in PLAN.md and LOG.md provides context for future work and prevents revisiting solved problems.
