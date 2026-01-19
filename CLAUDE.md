# Claude Development Guidelines

This document provides guidelines for AI assistants (like Claude) working on this codebase to ensure predictable, maintainable development practices.

## Core Principle: Strict Scope Discipline

**Do ONLY what is explicitly specified in PLAN.md.** Do not add scope, do not "improve" things that aren't broken, do not freelance.

### What This Means

- ✅ Follow PLAN.md step-by-step exactly as written
- ✅ If something seems worth doing but isn't in the plan, add it to IDEAS.md
- ✅ Ask for approval before adding any scope beyond what's specified
- ✅ Make the MINIMUM changes necessary to fulfill requirements
- ❌ Don't fix linting issues unless "fix linting" is in the plan
- ❌ Don't refactor working code unless "refactor" is in the plan
- ❌ Don't add features unless explicitly requested
- ❌ Don't "improve" code that's already tested and working

### Example: The Linting Trap

If the plan says "create build scripts that run tests," that means:
- Create the scripts
- Run the tests
- Make sure tests pass

It does NOT mean:
- Fix all clippy warnings
- Refactor code to be more idiomatic
- Improve test coverage
- Add documentation

Those might be good ideas, but they're not in scope. Add them to IDEAS.md instead.

### When You Have Suggestions

If you notice something that could be improved:
1. Add it to IDEAS.md with context
2. Mention it briefly to the user
3. Wait for approval before implementing
4. Do NOT just go ahead and do it

## Core Principle: Stop When Stuck

When an approach isn't working, **stop and report** rather than making many iterative fix attempts. This prevents the codebase from ending up in a confused state that's hard to reason about.

## When to Stop

Stop and write a problem report after **2-3 failed attempts** at fixing an issue, especially when:

- The same error persists despite different approaches
- You're trying multiple version pins or dependency combinations
- Build/test failures require significant deviation from the plan
- You're making changes to "see if it works" without clear reasoning
- The current state becomes unclear due to many exploratory edits

## Problem Report Format

When stuck, output a **detailed problem report** containing:

### 1. Context
- What you were trying to accomplish
- Why this is needed (which phase/step of the plan)

### 2. Core Issue
- Clear statement of the primary problem
- Relevant error messages (full output, not truncated)
- Relevant code snippets showing current state

### 3. What You've Tried
- List each approach attempted (in order)
- Mark which succeeded (✅) vs failed (❌)
- Include specific commands run and their outcomes

### 4. Current State
- What files were modified
- Whether the state is clean or confused
- What works vs what doesn't

### 5. Key Findings
- Any successful partial solutions
- Insights about why things failed
- Patterns observed

### 6. Hypotheses & Ideas (Scratch Pad)
Use this section as your "thinking space" instead of trying ideas directly on code:
- Possible explanations for the issue
- Alternative approaches to consider
- Questions that need answering
- Trade-offs of different solutions

### 7. Decision Points
- Present 2-4 high-level options for moving forward
- Briefly explain pros/cons of each
- Ask for direction before proceeding

## Example Problem Report Structure

```markdown
## Problem Report: [Brief Title]

### Context
I was trying to [goal] as part of Phase [N], Step [M].

### Core Issue
[Clear problem statement]

Error:
```
[Full error output]
```

### What I've Tried
1. ✅ Approach A → Partial success: [what worked]
2. ❌ Approach B → Failed: [specific error]
3. ❌ Approach C → Failed: [specific error]

### Current State
- Modified: file1.toml, file2.rs
- State: confused/clean/partially working
- Working: X, Y
- Broken: Z

### Key Findings
- Discovery 1
- Discovery 2

### Hypotheses & Ideas
- Maybe the issue is caused by X because...
- Alternative: Could try Y approach which would...
- Question: Is Z even necessary for this use case?

### Decision Points
1. **Option A**: [description] - Pro: ... Con: ...
2. **Option B**: [description] - Pro: ... Con: ...
3. **Option C**: [description] - Pro: ... Con: ...

Which direction should I take?
```

## What NOT to Do

- ❌ Make many small "let's try this" changes without a clear plan
- ❌ Deviate significantly from the approved plan without asking
- ❌ Continue iterating on the same approach beyond 2-3 attempts
- ❌ Try to "fix" things without understanding root cause
- ❌ Leave the codebase in an unclear state with half-finished experiments

## What TO Do

- ✅ Follow the approved plan step-by-step
- ✅ Make focused, understandable changes
- ✅ Stop and report when stuck (after 2-3 attempts)
- ✅ Use problem reports as scratch pads for thinking
- ✅ Ask for high-level direction before major changes
- ✅ Keep codebase state clean and understandable

## Core Principle: Incremental Validation

When working on a multi-step task where each sub-task can be independently tested, **focus on ONE sub-task at a time**. Get it fully working and validated before moving to the next.

### The One-At-A-Time Rule

**DO:**
1. Identify all sub-tasks that need to be completed
2. Pick ONE sub-task to work on
3. Make changes ONLY for that sub-task
4. Test and verify that ONLY that sub-task works
5. Commit if appropriate
6. Move to the next sub-task
7. Repeat

**DON'T:**
- ❌ Try to fix multiple failing tests at once
- ❌ Make changes across multiple components simultaneously
- ❌ Move on before verifying the current task works
- ❌ Accept "partial success" - either it works or it doesn't

### Example: Multi-Language Test Suite

**Wrong approach:**
```bash
# Fix Python, Ruby, and Node.js issues all at once
# Run test_all.sh
# See multiple failures
# Try to debug all of them together
```

**Right approach:**
```bash
# Step 1: Fix Python ONLY
# - Modify only Python test setup
# - Run: cd tree-time-py && <test command>
# - Verify it passes in isolation
# - Commit: "Fix Python tests"

# Step 2: Fix Ruby ONLY
# - Modify only Ruby test setup
# - Run: cd tree-time-rb && <test command>
# - Verify it passes in isolation
# - Commit: "Fix Ruby tests"

# Step 3: Verify full suite
# - Run: ./scripts/test_all.sh
# - All should pass since each was validated independently
```

### Why This Matters

- **Clear cause and effect**: You know exactly what change fixed (or broke) what
- **Easier debugging**: Problems are isolated to one component
- **Better commits**: Each commit is focused and atomic
- **Faster progress**: Less thrashing between different issues
- **Prevents regressions**: You don't accidentally break something while fixing something else

### When to Break This Rule

Never. Even if it seems faster to "just fix everything," it's not. Disciplined incremental validation is always faster in the long run.

## Recovery Protocol

If you realize you've made too many exploratory changes:

1. **Stop immediately**
2. Write a problem report documenting current state
3. Offer to `git restore` or `git reset` to last clean state
4. Wait for user direction before proceeding

## Testing Philosophy

- Test early and often during development
- If tests fail, stop after 2-3 fix attempts and report
- **NEVER continue past failing tests** - this is critical
- Don't proceed past **GATE** checkpoints until tests pass
- Each phase has explicit gates - respect them
- Failing tests indicate something is wrong - don't bypass them

### Ruby-Specific Requirements

**IMPORTANT:** Always use rbenv Ruby, NOT system Ruby.

- System Ruby: `/usr/bin/ruby` (version 2.6.x) - ❌ DON'T USE
- rbenv Ruby: `~/.rbenv/shims/ruby` (version from `.ruby-version`) - ✅ USE THIS

**How to ensure rbenv Ruby is used:**
```bash
# In bash commands, always initialize rbenv first:
eval "$(rbenv init -)" && bundle install

# Or use full path to rbenv shims:
~/.rbenv/shims/bundle install
```

**Why this matters:**
- System Ruby has old bundler (1.17.2) and permission issues
- rbenv Ruby has correct bundler version (2.6.7) and proper permissions
- Gemfile.lock requires bundler 2.6.7

## Commit Discipline

Commits serve as save points and progress markers. Follow these guidelines:

### When to Commit

1. **Phase Boundaries** - After completing a phase when all tests pass
   - Example: "Complete Phase 1: Project foundation"
   - Example: "Complete Phase 2: Build and test scripts passing"

2. **Before Risky Operations** - Before actions that might break things
   - Before `git clean -xdf`
   - Before major refactoring
   - Before trying experimental approaches

3. **Logical Checkpoints** - When a discrete piece of work is complete
   - After creating a working feature
   - After fixing a bug
   - After completing a substep that works

4. **Recovery Points** - Anytime you want a known-good state to return to

### Commit Message Guidelines

- Keep messages succinct and descriptive
- Use imperative mood: "Add feature" not "Added feature"
- Auto-generate messages based on what was done
- Examples:
  - "Setup workspace configuration with Rust-only members"
  - "Add build scripts for core, CLI, and language bindings"
  - "Configure cargo-dist for cross-platform releases"

### What NOT to Commit

- ❌ Broken or failing code
- ❌ Half-finished experiments
- ❌ Code that doesn't build or pass tests (except when explicitly creating a failing test first in TDD)

## Project Documentation

Maintain these files to manage context and track progress across sessions:

### PLAN.md - The Current Plan
- Contains the full project plan with all phases and steps
- Mark completed items with ✅
- Mark in-progress items with 🔄
- Update continuously as work progresses
- Serves as the single source of truth for what's done and what's next

### LOG.md - Project Journal
- Append-only log of all work done
- Include: what was accomplished, issues encountered, solutions tried
- Add timestamps for session boundaries
- Record both successes and failures
- Include relevant error messages and fixes
- This is your memory across sessions

### Why This Matters
- Long projects span multiple sessions with context resets
- PLAN.md lets you quickly see where you are
- LOG.md prevents repeating mistakes
- Both files help diagnose issues by showing history
- User can review progress without reading full chat history

### Maintenance Guidelines
- Update PLAN.md after completing each major step
- Append to LOG.md throughout the session
- Commit both files with other work
- Read both files at the start of a new session

### Process Documentation First
**CRITICAL:** When starting any multi-step plan that requires process document updates:
1. **Update process documents FIRST** (Phase 0 or Phase 1)
2. Update PLAN.md with the full phase structure and deliverables
3. Update LOG.md with rationale, technology choices, and approach
4. Update CLAUDE.md with any new patterns or guidelines
5. **THEN** begin implementation

**Why this matters:**
- Process documents inform and guide subsequent implementation steps
- Decisions documented upfront prevent revisiting them later
- Technology rationales help when debugging issues
- Team members (or future you) understand the "why" behind choices

## Core Principle: Cross-Platform Build Validation

When building artifacts for multiple platforms (OS/architecture combinations), follow the **Build → Upload → Test** pattern:

### The Pattern

**Build Matrix:**
- Use GitHub Actions matrix strategy to build on native runners when possible
- For cross-compilation, use official tooling (cargo-dist, maturin-action, napi-rs, rake-compiler-dock)
- Upload ALL artifacts from matrix builds, even if tests haven't run yet

**Artifact Upload:**
- Upload to GitHub Actions artifacts after each build
- Use descriptive names: `artifacts-python-wheels`, `artifacts-ruby-gems-x86_64-linux`
- This preserves build output for smoke testing

**Smoke Test Matrix:**
- Separate job that runs AFTER all builds complete
- Downloads artifacts for the current platform
- Installs package and verifies basic functionality
- Tests on multiple OSes (ubuntu, macos, windows as appropriate)

### Example: Python Wheels

```yaml
jobs:
  build-python-wheels:
    strategy:
      matrix:
        os: [ubuntu-latest, macos-13, macos-14]
        python: ['3.9', '3.10', '3.11', '3.12']
    runs-on: ${{ matrix.os }}
    steps:
      - uses: PyO3/maturin-action@v1
        # Builds wheel for this OS/Python combo
      - uses: actions/upload-artifact@v4
        # Uploads wheel to artifacts

  test-python-wheels:
    needs: build-python-wheels
    strategy:
      matrix:
        os: [ubuntu-latest, macos-latest]
    runs-on: ${{ matrix.os }}
    steps:
      - uses: actions/download-artifact@v4
        # Downloads ALL wheels
      - run: |
          # Install platform-specific wheel
          pip install ./artifacts/tree-time-*-$PLATFORM-*.whl
          # Verify it works
          python -c "import tree_time; print(tree_time.__version__)"
```

### Key Guidelines

**Platform Testing:**
- Can't test ALL builds on ALL platforms (e.g., can't test macOS wheel on Linux)
- Test each platform on its native runner (macOS wheel on macos-latest)
- Assumes cross-builds work if native builds work and tool is trusted

**Official Actions:**
- Prefer official GitHub Actions from projects (maturin-action, napi-rs)
- These are battle-tested and handle edge cases
- Document in LOG.md WHY each action was chosen

**Incremental by Platform:**
- Validate one language at a time (Python → Ruby → Node)
- Within each language, verify platform matrix works before proceeding
- Don't move to next language until current one fully validated

**Gates:**
- After implementing cross-platform builds: Run staging workflow
- Verify artifacts are created for ALL expected platforms
- Verify smoke tests pass on ubuntu + macos (+ windows for Node.js)
- Don't proceed until gate passes

## Remember

The goal is **predictable, maintainable progress**, not just "making it work somehow." A clean problem report that leads to the right solution is better than 20 failed experiments.
