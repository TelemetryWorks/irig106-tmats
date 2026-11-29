# Document-local structural name candidate scan

This slice lifts the reviewed per-item `RawItem::match_name` matcher to one
immutable in-memory document. It is a diagnostic structural scan, not a
registry, wildcard/CLI grammar, effective field result or qualified-record API.
No core dependency, owner choice or new standard reading is introduced.

The caller supplies the same explicit reviewed `NamePattern` metadata and
edition basis as before. For the fixture, R-x\TK1-n is 106-24R1 Chapter 9
Table 9-4, p. 9-48; section 9.4.2 p. 9-2 and approved INT-036/038 govern
projection, ASCII case and canonical index identity. Existing full-name
matching is reused, not replaced by a raw substring or a new private grammar.

`TmatsDocument::name_candidates` checks INT-037's whole-document leading
marker before exposing an iterator, even with no matching names. It scans
retained physical items, returning each whole structural match or operational/
encoding matching error with its original RawItem and zero-based physical
ordinal. Nonmatches are skipped. An ordinal counts all retained regions,
including malformed/layout ones, and is meaningful only with this borrowed
immutable document. It is not a persisted ID or a cross-document identity.

Errors are NOT matches or absence. An affected name produces a located error
entry and iteration may continue; the caller can stop on an allocation error.
No blanket document success or semantic absence follows from exhaustion.
High bytes/empty/otherwise invalid values do not affect a usable name match.
Missing-colon and unterminated raw-only regions have no fabricated name.
All duplicates/raw spellings remain in source order. Successful matching
never classifies duplicates, defaults, field validity or record completeness.

The iterator owns no collected result/index. Each attempted match retains the
existing fallible capture-allocation behavior; returned captures are caller
owned, NOT an aggregate-budget proof. Raw slices borrow the document.
Candidate Debug shows only ordinal, raw span and match/error category, never
payload. No severity, wire code, renderer or report schema is chosen.

Requirements L3-VIEW-058/060/061/062/064 have executable prerequisite tests,
not new acceptance markers. Bound queries, exact canonical-key lookup,
ANY-name raw literal lookup (owner Q5), reviewed-registry wildcards, related
presence damage, scalar states, record qualification/provenance and INT-031
access remain separate. This raw diagnostic API does not authorize semantic
or governing use of cut/ambiguous records. No record qualification is removed
or upgraded: there is no record-classification wrapper implemented here.

Independent oracles list physical ordinals/ranges and original values, vary
source permutations and document scope, and test malformed separators/group,
COMMENT value look-alikes, high-byte name errors, high-byte values, zero values,
canonical index captures and the document marker guard. Replay and pointer
identity stay pinned. Trace stays 25/487; no implementation completeness claim
is inferred from the existence of a document scan.
