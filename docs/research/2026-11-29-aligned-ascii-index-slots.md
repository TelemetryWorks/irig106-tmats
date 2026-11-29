# Aligned ASCII index slots (source-alignment slice 2)

Authority: reviewed #172 plan and #173 shape probe, owner-approved INT-035–042
and accepted #84/#86/#90 analyses. Fixtures reuse 106-24R1 Chapter 9 Table 9-4
R-x\TK1-n p.9-48, Table 9-7 D-x\WP-y-n-m-e / D-x\MNF\N-y-n-m p.9-117,
and Table 9-2 G\106 p.9-10. No registry rows or new interpretation activate.

Implemented interface: RawItem::aligned_ascii_indices re-probes the CURRENT immutable
name/pattern. Only ExactShape creates a private borrowed slot iterator. Every
other shape returns an explicit Unaligned(probe), not an empty successful iterator;
marker errors still refuse. Public probe metadata cannot authorize construction.
No aligned slots are exposed for wrong arity, another literal family, raw-only
EOF material or any high-byte/separator damage.

Each actual hyphen yields one slot in declared order, with Occurrence or a
zero-based (part,index) position, raw span/borrowed bytes, and Readable(IndexToken)
or Unusable state. Bad/empty slots never compact the tuple. Literal digits and
zero-index parts produce no slots. Position labels are not parent/governed roles:
the caller still needs its reviewed mapping. Wrong-arity source remains unassigned;
readable-prefix proofs and scoped presence/counters are later slices.

Spans begin immediately after '-' and end at the next actual '-'/'\' or the
whole-name projected window end. Omitted controls INSIDE that window remain in
the token's raw span, including edges before a separator. Whole-name edge layout
stays in the full raw-name span/bytes, not an interpreted final token; this matches
the existing NameMatch/INT-036 boundary. Internal SP is not trimmed from a slot.
IndexToken supplies INT-038 canonical strings/information with no numeric width
limit or range approval. Readable zero/out-of-domain values are retained.

Iterator construction/yielding allocate nothing and change no source/ledger.
Only source bytes drive traversal. The iterator borrows the document, not its
temporary RawItem/pattern, and can be traversed once with fused exhaustion.
Unexpected checked bounds/projection errors emit once and end this iterator,
not a reader run or record. Debug is fixed metadata only. Collecting/retaining
outputs is caller storage, not automatically admitted; slice 3 adds managed
retention before production aggregate consumption. No key, field state, member,
parent assignment, presence or record authority is returned.

Verification: signed bad-m example with e preserved, empty/control-only/sign
and internal-SP slots, canonical controls/zeros/above-u64 tokens, nested parts and
literal digits, duplicates/absolute offsets, raw borrowing and source preservation,
non-exact/marker refusal, fused iteration and exact Debug. A 100-case independent generated
raw-token span/canonical oracle checks edge layout without using production
projection helpers. No L3 acceptance marker or intensive-completion claim.

Local verification: seven focused tests, including the 100-case independent
oracle; 339 workspace tests pass, fmt/Clippy with warnings denied, trace check
and diff check pass. Nine compiled mutants are killed by the focused suite:
skip unusable, skip empty, wrong part number, no per-part index reset, raw start
+1, untrimmed name window, token crossing a path separator, bypass fresh shape
gate, and Debug payload instead of metadata. No allocation fault seam is needed
for this borrowing-only iterator. Cross-width/MSRV checks remain in CI.
