# Public standalone writer: caller-owned error retry

Implementation of [ADR-0045](../adr/0045-write-to-interrupted-without-auto-retry.md)
on main `734720d51d3c534611c27b3f8f03002dc9688722` (#292 merge). The ADR
records only the owner's 2026-12-09 choice, **"C: No auto-retry (Recommended)"**,
not wider writing or release approval. The decision record remains plain text:
`coordination-work/owner-decisions-2026-11-28.md` (outside this repository).

## Reproduction and resulting behavior

Before changing production code, the new public-route test
`permanently_interrupted_writer_returns_the_original_error_without_retry`
failed against the legacy `write_all` body. The sink returns Interrupted on
every attempt and panics on call five, after a four-call bound. The failure was
`automatic Interrupted retry exceeded call bound`, not a process timeout. The
run selected that one test (five other replay tests filtered), under a 90-second
timeout. The same test now returns the original error after exactly one call.

[std::io::Write::write_all](https://doc.rust-lang.org/std/io/trait.Write.html#method.write_all)
retries Interrupted. Owner option C assigns that decision to the caller of
`write_to` instead. This is host I/O policy, not an IRIG field/domain rule.
The signature remains `write_to(&self, &mut dyn Write) -> io::Result<()>`.

The writer calls `write` on the remaining source, advances only by a legal
positive acceptance, and returns the first error by value through `?`.
Interrupted and WouldBlock get no special retry. Empty sources make zero calls;
zero progress yields WriteZero, and an over-reported count yields InvalidData
before indexing. It never delegates to an overridden `write_all` or flushes.

A later caller invocation starts at byte zero. Already accepted bytes remain
in the external sink; no rollback, atomic-file or durability claim is made.
The caller chooses a fresh destination or otherwise manages any accepted prefix.
Source bytes, storage, regions and findings remain unchanged.

## Tests and scope

The independent oracle is each literal original byte vector, not re-rendered
frames or parsed fields. Existing all-byte and short-write oracles remain.
New/updated public tests pin:

- Perpetual interruption stops after one call with the same custom cause object.
- Three transient interruptions require three explicit calls; a fourth chosen
  call completes legal one-byte short writes.
- Every partial prefix at caps 1/2/3, for Interrupted, WouldBlock,
  PermissionDenied and BrokenPipe: exact remaining-byte offers, exact call
  counts, same cause identity, unchanged nonempty framing/high-byte/character
  findings, unchanged source pointer/storage and retained external prefix.
- An explicit fresh-sink retry delivers the whole original sequence from zero.
- Empty/full completion never polls an armed error; zero and oversized counts,
  including oversized-after-short, stop without success or indexing panic.

No source buffer, admission control, budget charge, public item, dependency or
producer route is added. Progress uses local borrowed-slice state; continued
calls advance by at least one byte, so adapter work is O(M + calls), with no
error-retry loop. Sink execution and its allocations remain caller behavior.
The private paged replay implementation and its allocator/ledger regressions
are unchanged; only its requirement markers/comments now reflect closure of
the standalone progress obligation.

L3-WRT-007/008 cover the two current adapters. L3-WRT-005 has no completion
marker: public qualified paged replay remains open. The regenerated trace
matrix keeps L2-WRT-003 and L1-WRT-001 **Partially Implemented**. Normalization,
counter rewriting, checksum stamping and packet output are separate gates.

## Mutants

Each mutation ran separately in `cargo test -p irig106-tmats --all-features
--test replay`, with all nine tests in that integration target and a 90-second
timeout. The source was restored after each run. These are focused integration
target runs, not claims of lib/doc mutant coverage.

| Mutant | Result | Passed / failed |
| --- | --- | --- |
| Restore `writer.write_all(&self.source)` | KILLED | 4 / 5 |
| Retry Interrupted in the new loop | KILLED | 6 / 3 |
| Rebuild error from kind, discarding original cause | KILLED | 6 / 3 |
| Report success after the first short write | KILLED | 3 / 6 |
| Report success on zero progress | KILLED | 7 / 2 |
| Refuse zero progress only before the first accepted byte | KILLED | 8 / 1 |
| Compare oversized acceptance to whole source, not remaining slice | KILLED | 8 / 1 |
| Advance the wrong side of the remaining slice | KILLED | 4 / 5 |

## Pre-release compatibility check

This is an intentional behavior change **before the first 0.1.0 publication**;
the workspace remains at 0.1.0. Read-only registry checks on
2026-12-10 at 08:04 UTC found only the library's 0.0.1/0.0.2 placeholders and
HTTP 404 for the CLI. Sources:
[library API](https://crates.io/api/v1/crates/irig106-tmats),
[CLI API](https://crates.io/api/v1/crates/irig106-tmats-cli).
There was no remote `v0.1*` tag. No version, release or publication is created.

cargo-semver-checks **0.52.0**, all features, against main `734720d5`, under
patch-level structural API rules: **235 passed, 44 skipped**, no required API
version update. Public signatures/items and trait implementations are unchanged.
This check does not certify runtime-behavior compatibility: callers now observe
Interrupted immediately. The CHANGELOG and rustdoc call it out explicitly.
The [Cargo compatibility guidance](https://doc.rust-lang.org/cargo/reference/semver.html)
separates structural checks from runtime judgments. Under this repository's
existing release policy, a breaking change after 0.1 publication requires the
0.x major step (e.g. 0.2); this pre-release choice is settled before that promise.

## Validation

Separate full workspace all-features baselines passed: **499 lib**, **562
integration** across 97 result blocks, and **29 doc** tests. Each scope had its
own invocation and 900-second timeout. Afterwards, the invalid-progress fixture
was extended to pin zero progress at every short-written prefix; the complete
nine-test replay target and all eight mutants were rerun. Normal CI supplies
the final OS/MSRV/i686 regression runs. Format, Clippy (all targets, warnings
as errors), trace regeneration and relative file-link checks also pass.
