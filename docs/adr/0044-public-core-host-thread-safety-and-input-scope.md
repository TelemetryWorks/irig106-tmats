---
status: accepted
date: 2026-12-04
decision-makers: Joey (owner)
---

# 0044 — Thread-safe public core host, one input per Host in 0.1

Under [ADR-0033](0033-owner-signoff-and-independent-ai-interpretation-review.md),
the coordinator supplied these owner choices dated **2026-12-04**:

- Q-A: **"THREAD-SAFE"**.
- Q-B: **"ONE INPUT PER HOST"** for 0.1.

The date is supplied by the coordinator; its time zone is not separately
specified. The decision record is
`coordination-work/owner-decisions-2026-11-28.md` (outside this repository).
These quotes record only the two choices, not approval of the wider #280
contract, its implementation or its allocator evidence.

Host and every public view must be Send + Sync, matching #241, with conditional
bounds for generic reader-facing types. Replace the private raw pointers used
only for identity comparison with plain IDs or address values, preserving
identity checks. The crate remains `#![forbid(unsafe_code)]`: no unsafe impl.
Compile tests must pin Send + Sync on Host and every public view.

For 0.1, one Host accepts one input, with no cross-file continuity. Chapter 10
§10.5.1, as quoted in [§6.9 of the Chapter 10 guide](../TMATS-IN-CHAPTER-10.md#69-a-recording-in-several-files),
requires each recording file to begin with its own setup record.
[INT-045](../INTERPRETATIONS.md#int-045) does not infer a session from a file
boundary. A future continue-with-next-file API would require an explicit caller
assertion and would be additive in a later 0.x release.

Implementation still waits for #280 contract approval and merge.
