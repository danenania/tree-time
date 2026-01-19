# Rename Plan: tree-time -> tree-time

## Principles
- Keep current behavior and logic unchanged; rename only.
- All tests/builds pass now; any failures after rename indicate a rename mistake.
- No config/workflow changes unless required by the rename itself.
- Keep changes minimal and reversible; validate each step.

## Target Naming
- Repo/app name: tree-time
- CLI: tree-time with alias `tt`
- Language-specific naming:
  - Rust crate: `tree_time` (crate name uses underscore), package name `tree-time` if needed for registries
  - Python package: `tree_time` (module), distribution name `tree-time`
  - Node package: `tree-time` (npm), JS module `tree_time` or `treeTime` depending on existing conventions
  - Ruby gem: `tree-time` (gem), module `TreeTime`

## Scope (What must change)
- Directory names containing `tree-time`
- Repository metadata: README, LOG, CLAUDE, CHANGELOG, LICENSE headers if present
- CLI binary name and scripts invoking it
- Package manifests: Cargo.toml, pyproject.toml, package.json, gemspec
- Language module paths/identifiers and import paths
- CI/build scripts and publish scripts
- Test fixtures and snapshots referencing `tree-time`
- Documentation examples and usage snippets

## Exclusions
- No logic or behavior changes.
- Do not change previously stabilized package naming choices unless required by rename.
- Do not modify test expectations beyond name substitutions.

## Execution Steps
1. Create a fresh rename branch from current clean baseline.
2. Inventory all references to `tree-time` (case variants) and list affected files.
3. Rename top-level directories and internal folders that contain `tree-time`.
4. Update package manifests for each language target.
5. Update CLI binary name and add `tt` alias.
6. Update code-level module names/imports to new names.
7. Update documentation and references (README, LOG, CLAUDE).
8. Regenerate any auto-generated artifacts if required by rename tooling.
9. Run full test suite and dry-run publish checks.
10. Fix only rename-related breakage; no logic changes.

## Validation
- `./scripts/test_all.sh`
- `./scripts/test_dry_run.sh`
- Confirm CLI `tree-time --help` and `tt --help` work

## Rollback Strategy
- If tests fail, revert the last rename step and isolate the incorrect rename.
- Only proceed when the prior step is green.
