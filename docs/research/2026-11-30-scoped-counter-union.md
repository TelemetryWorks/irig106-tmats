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
