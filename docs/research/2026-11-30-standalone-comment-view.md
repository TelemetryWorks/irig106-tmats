# Standalone COMMENT ordered raw collection

Authority: 106-24R1 Ch9 §9.4.2 pp.9-2–3, approved INT-036/037 whole-name
projection, and owner-signed INT-039 with the independently approved/owner-
accepted [development analysis](2026-11-28-index-duplicate-counter-development-analysis.md)
(#86 3a1b590). Repeated standalone COMMENT is an ordered collection by owner
policy, not a claimed printed repeatability guarantee. Group COM fields are
separate reviewed scalar slots (Table 9-2 p.9-13 / Table 9-4 p.9-84).

TmatsDocument::standalone_comments exposes a dedicated borrowed ordered view
using the existing exact literal-name lookup for fixed COMMENT. It retains ALL
recognized original items in physical order, including repeated equal values,
empty and high-byte/opaque values. It does not concatenate, deduplicate, validate
or decode them. The original document/item store owns retention; the view adds
no retained result Vec or source copy. Its cardinality is OrderedCollection for
the recognized query target, not a classification of failed-name diagnostics.

Entries have recognition status plus original raw item/ordinal, not a structural
NameMatch or scalar proof. Per-item unprojectable names remain located errors,
including foreign visible groups, and traversal continues. They are scan
observations, not proof that those names were COMMENT or its value was Invalid.
This deliberately reuses #133/#135's conservative literal-scan behavior. The
whole-document marker gate precedes all results, including empty/raw-only input.
No EOF/missing-colon name is fabricated. Whole-name matching/ASCII case/name-edge
layout/control omission reuse the already reviewed lookup, never path components.

Raw collection access does not qualify a record or prove absence/completeness,
select a scalar/default or upgrade NonAmbiguous. Group COM still goes through
its separate explicit SingleEntry metadata and INT-039 duplicate finding gate.
Unreviewed cardinality remains a typed refusal with raw multiplicity visible;
this view never guesses unknown/private scalar semantics. No registry row or
human-review file/hash changes; source bytes/findings/replay remain intact.

The view, entries and diagnostics borrow existing backing with no allocation or
ledger mutation. Retained inline controls/backing remain host aggregate retention.
Debug is bounded metadata only, and iterators are fused/independent. No complete
assembler/matrix/field/default/checksum or whole-reader memory/RSS claim. Planned
L3-READ-032 test markers cover this document-local view and existing explicit
unreviewed-cardinality refusal, not registry discovery/effective scalar resolution.

Tests specified before code: literal ordinals/spans/pointers and all values;
six orders of equal/empty repeats; COM versus COMMENT and unknown cardinality;
whole-name false matches/EOF, marker refusal before empty success; located
foreign-name errors in order with continuation; projected controls preserve
findings; bounded Debug, replay and unchanged admitted ledger/backing.

Eight executable tests now pin all specified literal/permutation/guard/error/
resource boundaries. Ten meaningful compiled mutation probes are killed: wrong
query/cardinality, recognition error loss, ordinal corruption, skipped members,
forced refusal, payload Debug, filtered/stopping errors and marker-preflight loss.
These are mechanism regression tests, not an intensive-coverage completion claim.

Final local checks: 413 workspace tests pass; formatting, Clippy/rustdoc with
warnings denied, trace and diff checks pass. Marker coverage is 28/487;
L2-READ-013 remains partial. The original literal scanner, all comparison files/
hashes, dependency manifests and required workflow/job names are unchanged.
