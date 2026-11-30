# Located scalar duplicate groups — explicit definition metadata

Authority: owner-signed INT-039 (sources: 106-24R1 §9.4.2 pp.9-2–3, PROGRAM NAME
G\PN Table 9-2 p.9-10; group COMMENTS G\COM p.9-13 / R-x\COM Table 9-4 p.9-84),
INT-038 canonical identity, and the independently approved/owner-accepted
[index/duplicate development analysis](2026-11-28-index-duplicate-counter-development-analysis.md)
(#86 at 3a1b590). Planned obligations: L3-READ-030/031/032/033 and later
L3-VIEW-003/004. This slice implements only the located finding mechanism for
one document's already admitted scan under caller-reviewed scalar metadata.

The caller must supply cardinality for the exact reviewed definition/pattern
that produced the collection: SingleEntry, OrderedCollection or Unreviewed.
Only SingleEntry permits a scalar duplicate scan. Others give explicit typed
refusals, not successful empty findings or inferred singularity. Raw candidates,
spans, errors and applicable index-spelling collisions remain accessible.
Standalone COMMENT is not representable as a structural NamePattern, so this
primitive does not implement its ordered raw collection or fabricate a key.
It must never be treated as a scalar merely because it has no index. Group COM
is separate: a caller-reviewed single-entry COM definition can use this scan.

A complete canonical key occurring at least twice gives ONE located group at
its first occurrence. All matching items remain members in input order, including
identical repeats, empty/high-byte/independently invalid values and non-adjacent
copies. Different occurrences/paths/index tuples remain distinct keys. No
value inspection, first/last selection, coalescing, defaults or source repair.
Each location is the original whole-name span, not an envelope over other data.
Errors have no usable key and stay in entries(); missing duplicate findings do
NOT prove scalar uniqueness, semantic absence or sufficient damage coverage.

A proved duplicate has INT-039's ambiguous-singular consequence, but this API
exposes no singular effective value. General field states, candidate validation,
record INT-048 aggregation, eligibility/INT-031 opt-in, registry discovery and
checksum indeterminacy/stamping stay with their reviewed later layers. Existing
qualified presence still requires accurate host record facts; a duplicate scan
never certifies NonAmbiguous. It neither upgrades records nor hides findings.

Reuse the admitted collection's existing source/capture ownership. Both scans
and repeated member/location traversals borrow it and allocate nothing; no ledger
change. Retaining/collecting group/control output remains host aggregate retention.
Worst-case quadratic key comparisons plus linear member traversals; no throughput
or whole-reader budget/RSS claim. Metadata-only Debug; no payload or key dumps.
The owner comparison document/hashes stay unchanged and rows stay inactive.

Tests specified before code: G\PN identical/empty/invalid repeats; literal source
ordinals, name spans, pointer/replay; distinct canonical slots including padded
and >u64 index identities; all six permutations, multiple groups and singleton
silence; group COM versus unreviewed/ordered cardinality; error retention and
fused independent traversals; independent index-spelling findings coexist.
L3-READ-031 markers cover only this explicit reviewed-pattern mechanism. They do
not mark reader-wide registry discovery, assembly provenance, COMMENT collection,
field resolution or other planned rows complete; L2-READ-013 stays partial.

Executable validation includes seven focused tests: literal member ordinals/name
spans, six input permutations, multiple canonical groups, nested/above-u64 keys,
errors before and between groups, explicit cardinality refusals on empty and
populated scans, pointer/replay and unchanged ledger, and coexisting spelling
findings. Thirteen meaningful compiled mutants are killed: singleton admission,
repeated group emission, stopping at errors, broadened/filtered/truncated members,
wrong locations, cardinality bypass/refusal, inverted/raw trigger comparisons
and metadata Debug expansion. No full intensive-coverage completion is claimed.

Final local checks: all 400 workspace tests pass; formatting, Clippy/rustdoc
with warnings denied, trace and diff checks pass. L3 marker coverage is 27/487;
L2-READ-013 is Partially Implemented. No manifest, dependencies, workflow names
or owner comparison artifact/hash files changed.

The separate [record-facet adapter](2026-11-30-duplicate-record-ambiguity.md)
now permits explicit host accumulation from these proofs: known duplicates force
Ambiguous, never clear cut or promote completeness. No-finding scans preserve
prior facts. Full record/matrix classification and actual record-ID/scope binding
remain separate; no registry/review artifact or checksum gate is waived.

The separate [standalone COMMENT view](2026-11-30-standalone-comment-view.md)
now supplies the raw ordered collection branch without constructing a scalar key
or proof. Group COM and explicit unreviewed-cardinality refusals remain separate;
registry discovery and effective singular field resolution stay pending.
