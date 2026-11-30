# Fresh scoped counter union: original document and query retention

Authority: independently APPROVED [#207 contract](2026-11-30-counter-scope-admission-contract.md)
at 63d0b101 and merged [#208 transaction plumbing](2026-11-30-counter-enclosing-admission.md)
at d4a98c73. Signed INT-038/039/040 roles/identity remain unchanged. Fixture
context: 106-24R1 §9.4.2 p.9-2, §9.5.1 a pp.9-5–6, WP/WI Table 9-7 p.9-117,
not an active/exhaustive MNF rule. No standard or recovery choice is added.

## Tests and design before implementation

A separate AdmittedScopedCounterUnion privately retains the actual receiving
&TmatsDocument, the exact ordered borrowed parent-reference slice and the original
retained union. Only the fresh document method constructs it; no wrapping,
adoption, Default, mutable fields or extraction API. Query tokens/source backing
remain borrowed, including empty/no-positive cases. Document identity is this
object during this borrow, never record/revision classification or content/hash/
empty-buffer identity. Foreign query tokens supply identity only, retaining
original query spans/notices rather than importing them as member evidence.

Share the existing allocation-free count and fresh-build scans with the old
unscoped method. Use the same immutable document/descriptor/query inputs for all
passes and retained fields. The scoped builder validates EVERY physical item
against a fresh receiving-document raw-item traversal: complete FramedRegion,
original raw-subslice pointer/length, exact sequence length and order. This is
additional to the old internal association/read/index checks. It occurs before
commit inside the single private transaction, so any foreign/inconsistent build
rolls back all buffers and charge. An empty build retains the actual &document
because an empty source sentinel cannot distinguish objects.

The actual scoped output type selects the enclosing charge before ANY buffer
allocation and at actual-capacity commit. Its embedded union header is not added
again. The union() accessor is an embedded borrowed view; its standalone inventory
is a subtotal, not another owner's refund. Release only complete scoped
managed_bytes once after actual release. Borrowed source/property/query backing
stays separately in the SAME ledger. No tuple Vec, second source copy, new index,
sort scratch, automatic refund/retry or allocator/RSS claim.

Six integration tests and five private unit tests are written before code:
missing scoped type/method compilation fails. They pin actual query references,
distinct empty/equal document objects, empty/no-positive scopes, literal different
parent scopes, original contributors, foreign canonical/zero/query spellings,
repeated references, moves, complete inventory, refusal/release/retry, guarded
requests and bounded Debug on a 512-parent tuple plus 10,000-digit token and
1 MiB opaque source. Public compile-fail examples will additionally pin the
source/query lifetime requirements; the original unscoped query freedom remains.

The mandatory private source oracles isolate each proof:

- An identical-bytes foreign document builds a completely internally valid
  union, then refuses against the receiving source with exact prior charge.
  Repeat with only BROKEN/empty/EOF regions, so no Aligned-read check masks it.
- A cfg(test)-only RawItem helper can replace its copied framing metadata.
  Keep raw span and pointer identical but change the colon syntax; old validate
  still passes and the new receiving-source comparison must refuse. The helper
  is absent from release/public API and changes no source bytes.
- Short/excess/reordered items refuse the source validator itself, independently
  of the existing Cartesian/count checks; no zip truncation.
- Actual scoped one-byte-short/standalone-header-only preflight and isolated
  enclosing-inline overflow never invoke a builder, on native/i686.
- Each allocation site and each/all spare capacities refuse with exact prior
  scoped owner binding/pointers/charge. Explicit relief/retry charges actual
  scoped bytes once; Drop never refunds.

This binds original document/query inputs only. Actual assembled-record identity,
reviewed/fresh/exhaustive rule declarations, applicability, basis and usable
explicit/default operand provenance, INT-031/034/048 record-use gates and required
counter-specific damage/coverage analysis remain separate before a bound report
or semantic evaluation. Existing mathematical views stay mathematical, including
when accessed through union(); no semantic false/pass or tuple reconstruction.
Registry rows remain inactive and owner comparison/checkpoint hashes unchanged.
Counter rewriting stays outside this work under every signed INT-066 A condition.


## Implementation and verification evidence

Both public admissions use the extracted allocation-free count and fresh private
build functions with the same document/descriptor/query. The old unscoped public
signature and its post-admission query freedom remain unchanged. The new scoped
path wraps the builder with validate_receiving_source INSIDE #208's reservation;
only then do the old internal checks, sort, actual commit and infallible scoped
header construction run. Full framing equality includes delimiter syntax, and
std::ptr::eq on raw slices compares pointer and length, not content.

The source tests also mix one genuine receiving item with a later internally
coherent foreign item/assessments, and independently corrupt first/last colon
syntax plus terminated-no-colon versus EOF state. Each old internal validation
passes first, isolating the new source guard. A source-only direct-validator test
pins complete lengths independently of the old Cartesian guard.

After initial tests, the two literal requested scopes were balanced to THREE
positives each, so wrong-query wiring is caught by expected contributor ordinals
rather than hidden by build-count refusal. An additional seventh integration test
runs six source permutations × both descriptor orders and checks source/query/
descriptor identity and complete mathematical gap neighbours after remapping.

All 23 compiled Rust 1.85 mutants were killed and restored:

| Scope | Mutations killed |
| --- | --- |
| Receiving source (11) | remove guard, remove pointer check, content equality, raw-span-only framing, raw/name-span-only framing, AND instead of OR, first-item-only, skip raw-only, ignore missing tail, ignore excess, move source check after commit |
| Retained binding/inventory/Debug (6) | empty query header, cloned document header, wrong-tuple build, inner subtotal as owner inventory, full query Debug, raw source Debug |
| Scoped transaction (6) | standalone preflight, standalone actual inline, commit planned, actual physical/assessment/index lengths instead of capacities |

Mutation runs used --no-fail-fast over lib and new scoped/legacy union/count/domain/
gap integration suites. The wrong-tuple mutant fails the balanced literal oracle;
source-after-commit fails exact ledger restoration. No compile failure or survivor
is counted as a kill. Three rustdoc compile-fail checks independently emit E0505
for the intended document/query/query-backing moves, and their positive release-
order control compiles. This is lifetime evidence, not record classification.
The new five library units run in the existing required i686 job unchanged;
no local 32-bit run is claimed. Borrowing/source inspection establishes no extra
payload/index allocation; unchanged accounting is not an allocator/RSS bound.

Injected prebuilt/corrupted foreign buffers are test fixtures used to isolate
source consistency from the old internal checks; they are not an adoption API
or an allocation-order proof. Production always builds them freshly inside the
reserved closure. The separate panicking-builder/header tests pin that ordering.

Final validation: all 563 workspace tests pass on Rust 1.85.0, including
three compile-fail and one positive-control documentation checks. Clippy (all
targets/features) and rustdoc (all features, no dependencies) pass with warnings
denied. Fmt, diff and trace checks pass; 367 relative Markdown links resolve.
Only interpretation-test references are regenerated; no new L3 marker (28/487).
Registry/source/comparison/checkpoint artifacts, Cargo files and CI/CodeQL job
names are unchanged, rows inactive. Remaining report/record/rule/basis/operand
gates and every INT-066 A rewriting condition stand.
