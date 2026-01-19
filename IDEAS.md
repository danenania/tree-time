# Future Improvement Ideas

This file contains potential improvements that are NOT currently in scope but might be worth considering later.

## Build & Testing

### Clippy Strict Mode
**Context:** During Phase 2, we hit ~9 clippy warnings in tree-time-core (style issues like collapsible_if, len_zero, etc.)

**Idea:** Add strict clippy checking as an optional, non-blocking step
- Current: Clippy runs with `-D warnings` (blocks on any warning)
- Proposed: Make clippy advisory-only, or add `STRICT_CLIPPY=1` env flag for opt-in strict mode
- Only enable a few high-signal lints: `suspicious_*`, `needless_borrow`, `precedence`

**Why it's not urgent:** Core code is already tested and working. Fixing style lints risks introducing bugs for marginal benefit.

**Status:** Deferred - not blocking any current phase

---

## Add more ideas here as they come up

Template:
```markdown
### [Idea Title]
**Context:** [What prompted this idea]

**Idea:** [Description of the improvement]

**Why it's not urgent:** [Why we're not doing it now]

**Status:** [Deferred/Under consideration/etc.]
```
