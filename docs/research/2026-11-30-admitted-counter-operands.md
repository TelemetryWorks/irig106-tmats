# Managed counter operand candidate retention (#210 stage 3)

Design/test specification before code. Authority: the reviewed
[counter source contract](2026-11-30-counter-operand-source-contract.md) #210,
[binding](2026-11-30-counter-operand-binding.md) #211 and
[fresh source scan](2026-11-30-counter-operand-candidates.md) #212, all merged.
MNF/WP fixture context: 106-24R1 Table 9-7 p.9-117; signed INT-035/038/039/040.
This is managed source/name evidence only, never local value reading, effective
resolution, Missing/default, usable N, membership, coverage or a counter pass.

The scoped owner's admission method first obtains the #212 scan, so marker then
actual-query-arity guards precede counting/debit, including empty/no-name text.
Count every physical entry without allocation with checked arithmetic. Plan
count × size_of(CounterOperandCandidate) + size_of(the enclosing retained owner),
checked throughout, and reserve ONCE before the fresh private exact build.
Guard before each push against first excess or insufficient reserved capacity,
then check final count. Reconcile actual slot capacity before publication.

The enclosing owner retains a reference to the actual scoped owner and the
original borrowed binding even for empty scans. Its scoped-owner metadata/query
lifetimes may be reborrowed to this collection borrow; there is no new owner or
tuple copy. Entries borrow original physical headers and source. Validate every
built entry's physical-header/document/query and descriptor backing identity
against these actual inputs before commit. Equal-bytes foreign owners refuse.
Per-item errors remain entries, not operation failures; private test injection
is not another public source/constructor path. No sorting, token arrays, nested
heap, NameMatch captures, source/value copy or extra index is introduced.

Every allocation, inconsistency or actual-capacity refusal drops the private
vector and restores the exact prior charge, preserving prior owners and source.
Release/retry is explicit, Drop does not refund, and shared-ledger locking covers
the entire call. Source, scoped owner, descriptor/tuple backing and caller control
remain separately accounted in the SAME aggregate domain. Inline copies embedded
in candidate slots are included in slot size; allocator-private overhead remains
uncertainty, not an RSS bound. Existing lazy inspection remains unadmitted.

Tests precede implementation: complete mixed physical inventory with adjacent
identical duplicates, zero/case aliases, opaque/empty/bad values, unknown and
contradictory slots, wrong shape, damage, missing-colon and EOF; original pointers,
ordinals and mapping/query order; zero-count actual-owner/header retention;
data-independent request refusal; aggregate prior-owner refusal/release/retry;
bounded Debug over 1 MiB. Private integer/build seams independently omit slot or
inline allowance, overflow multiplication/addition on both widths, induce real
CapacityOverflow, short/first-excess/short-capacity builds, request failure,
spare capacity reconciliation, defensive per-item errors and foreign identity.

All INT-031/034/048 eligibility and INT-066 A rewriting conditions remain
separate. Registry rows stay inactive; comparison/checkpoint hashes fixed.
No dependencies, workflow/job rename, interpretation or new L3 claim.
Next stage: independent raw decimal local read for each exact candidate, keeping
all errors/warnings; no singular resolver or assumed cardinality.

## Validation

MSRV 1.85 full workspace/all-features: 591 passed (93 library units, including
six new private seams, five new retention integration tests, and the existing
four lifetime doctests). Stable Clippy all targets/features and rustdoc with
warnings denied, fmt, trace freshness, relative Markdown file targets and diff
checks passed. Coverage stays 28/487. No Cargo dependency, CI/CodeQL name or
registry/source/comparison/checkpoint artifact changed. The unchanged required
i686 job runs the integer/build unit seams; native results claim no local i686 run.

Eighteen compiled mutations were all killed, using lib plus retention, lazy
operand and scoped-union integration targets with --no-fail-fast and no test-name
filter: build before reserve; omitted inline/slot charge; wrapping multiply/add;
planned commit; actual/inventory length instead of capacity; missing first-excess,
short-capacity or final-count guard; reserve zero; exact allocation omitted;
origin validation omitted; pattern-backing identity omitted; error entries
filtered; exact-only counting; Debug dumps entries. Sources restored. The marker
wiring test uses only the existing cfg(test) impossible marked owner, and the
per-item error test uses a new cfg(test) crate-private setter; neither adds a
release constructor, mutable source proof or alternate public reader. Private
layout tests isolate seven synthetic prior bytes; public integration fixtures
charge source, query, scoped storage and retained candidates to the same ledger.
