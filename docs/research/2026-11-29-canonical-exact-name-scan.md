# Canonical exact-name candidate filtering

This slice adds an exact-key filter over the reviewed document-local
structural scan. It relies on approved INT-036/038/039 and the candidate
contracts in L3-VIEW-001/002 and L3-VIEW-059/060/062. It introduces no core
dependency, new standard reading, wildcard syntax or field-value interpretation.

A caller first opens `name_candidates(pattern)` (including the existing
whole-document INT-037 gate), then calls `with_exact_key(&key)`. The key is
a complete `NameMatch`, constructed by the reviewed matcher. Before iteration,
the pattern must agree with the key's group, occurrence presence, ordered
literal parts and each part's index arity. Unsupported key/pattern pairing
returns a typed `KeyPatternMismatch`, never an apparently successful empty
query. Case follows Chapter 9 §9.4.2 p. 9-2, with INT-036 projection.

Successful names are filtered by the existing complete canonical NameMatch
identity, including every ordered index position (INT-038); values never
select a winner. Exact repeats and spelling variants remain in source order
with their raw items/locations and document-local physical ordinals. No value
validation, scalar cardinality, uniqueness or default is inferred. Zero
matches remains distinct from a match with an empty value, and proves no
semantic absence or presence condition by itself.

All matching errors from the underlying scan remain observable and located,
including foreign-group/unknown-name projection failures. They are scan
errors, not evidence that the requested key or value is invalid. They cannot
be silently discarded because the filter cannot compare an unavailable key.
Raw-only suffixes remain outside structural lookup; this does not settle
related-damage presence predicates (INT-042). No bytes/findings are changed.

The key may come from a separate query document: that supplies only a key,
not returned source candidates or missing values. Every returned raw item
still borrows the one scanned document. No index is collected. The filter
borrows its key without copying; existing fallible per-item capture allocation
and caller-owned retention remain uncharged, not an aggregate budget proof.
Candidate/iterator Debug remains bounded and prints no key/source payload.

This is a diagnostic exact-key primitive with explicit reviewed metadata,
not owner Q5's ANY-name raw literal path, a registry API, CLI grammar or
qualified-record access wrapper. INT-031/048 cut/access constraints and record
qualification/provenance remain separate, not upgraded by matching. No new
L3 acceptance markers: full qualified/query contracts remain incomplete.

Independent fixtures list literal ordinals/ranges and raw values, vary source
permutations, use different occurrence/index positions and path arities,
exercise >u64 string identities, verify empty versus absent matches, preserve
foreign-group errors and marker refusal, and test each pattern/key shape
mismatch independently. Expectations are not computed by the production
matcher or by cross-comparing two query paths alone.
