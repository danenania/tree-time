# Claude Development Guidelines

This document provides guidelines for AI assistants (like Claude) working on this codebase to ensure predictable, maintainable development practices.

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

## Remember

The goal is **predictable, maintainable progress**, not just "making it work somehow." A clean problem report that leads to the right solution is better than 20 failed experiments.
