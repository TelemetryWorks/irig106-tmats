# Private borrowed presence targets (#215 slice 1)

Design/tests before code. Authority: [#215 coverage contract](2026-11-30-counter-operand-resolution-contract.md)
APPROVED at 2fdec3b3 and merged; #177–181 presence proofs and #211–214 source/local
contracts. Signed INT-035/036/038/039/040/042; MNF/MML/WP fixture context is
106-24R1 Table 9-7 p.9-117. G\106/TK1 tests are explicit API shapes only (Tables
9-2 p.9-10 / 9-4 p.9-48), not certified counter roles or active definitions.

A crate-private target interface supplies Clone position iteration and checked
expected-token lookup by exact AsciiIndexPosition. The legacy wrapper validates
NamePattern::accepts_key and iterates actual captured occurrence/part indices in
unchanged syntactic order. The scoped wrapper retains the actual immutable
AdmittedScopedCounterUnion reference and original CounterOperandBinding. Its
constructor moves the existing marker-then-actual-query-arity guards from #212;
its positions iterate actual mapping pairs in supplied order and lookup uses
that pair's declared query_index, never its ordinal. No public target, factory,
custom reader, from_parts, source/tuple/key copy or NameMatch capture is added.

Use the scoped target in the EXISTING counter-name scan/read, preserving every
old source error, first-mapping contradiction, unreadable count, physical item,
root/query/binding pointer, order and public signature. This exercises the new
adapter in release rather than adding unused future machinery. The private
synthetic slot seams now use a real scoped target, not an alternate unbound
constructor. Expected-position invariant failures map to existing
InconsistentSlots there; slot projection errors remain located and unchanged.

Factor the legacy presence kernel's expected positions/values through its
legacy target. Its document marker still precedes key validation on all items,
including BROKEN/layout/EOF. Keep its aligned zip/order/first contradiction,
completed-prefix traversal, guard/error behavior and proof classes unchanged.
The completion witness may generically look up expected indices by exact
position, iterating only actual target positions, never a pattern arity or
numeric value. The witness shape/header/separator/arity/high-byte/literal/EOF
checks remain the reviewed #179 algorithm; failed witnesses never exclude.
Only the legacy target is connected to public presence in this slice. The
scoped target's expected indices can exercise the shared witness in private
tests; no public bound field-presence/reducer, field state or usable N is added.

Tests before implementation: original scoped/doc/query/binding identity even
empty; all 24 permutations with non-equal query values; repeated/unused queries,
canonical controls/zeros/>u64 and no slot shift; missing/undeclared expected
position is typed ProofMismatch; marker precedence and actual-arity guards;
legacy mismatch/iteration order plus bounded metadata Debug; same completion
witness under legacy/scoped targets including damage/EOF, negative indices and
wrong arity. Existing #177–181 and #211–214 suites must run unfiltered alongside
new private units; compiled mutations target query-index/position/order/guard
mistakes and shared-proof weakening. No claim of new L3 acceptance.

No heap/ledger changes or retained token/position array. Work follows actual
source/key/metadata slices; lookup may scan mappings and witness part selection
may traverse existing positions, with no magnitude-sized work or throughput
claim. All backing/control remains in the aggregate domain, not made free by
borrowing. INT-031/034/048, rule/basis/default and record provenance gates stand;
no Missing/default, effective resolver, scalar winner, member-index change or
counter pass. INT-066 A rewriting stays separate. Registry rows inactive;
comparison/checkpoint/source hashes and required CI/CodeQL job names stay fixed.

## Validation

Tests/design committed before production. MSRV 1.85 full workspace/all-features:
606 passed, including 103 library units (six new target/shared-witness tests)
and the four existing lifetime doctests. Clippy all targets/features and rustdoc
with warnings denied, fmt, relative Markdown file links, trace freshness and
diff checks passed. Coverage remains 28/487, with no new markers. All exports,
public signatures, dependency manifests, required CI/i686/CodeQL names and
registry/source/comparison/checkpoint artifacts are unchanged. Native validation
does not claim an i686 run; the unchanged CI job runs all bounded library units.

Twenty-one compiled mutations all killed. Each invocation selects lib AND the
actual #177–181 integration suites (diagnostic_parent_prefix,
admitted_diagnostic_name, diagnostic_family_constraints,
diagnostic_presence_evidence, document_presence, qualified_presence) plus the
#211–214 binding/lazy/retention/local suites, with --no-fail-fast and NO test-name
filter. Sources restored. Mutations: ordinal instead of declared query index;
coalesced positions; query zero; reversed supplied order; legacy part/index off
by one or shifted; missing legacy key, scoped actual-arity or marker guard;
completion part-filter/index/occurrence/arity/high-byte guards removed; Complete
names treated as open EOF; prefix constraints skipped; raw index equality; last
mapping contradiction; slot count mistaken for query arity; key validation moved
before marker. The scoped-marker kill uses the existing cfg(test) impossible
marked owner; it is guard wiring, not a release construction path. No new
synthetic source/target factory was added to release.
