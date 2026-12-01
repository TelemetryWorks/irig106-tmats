# Borrowed setup-sequence text source (#220 A1)

Design/tests before production. Authority: [#220 storage contract](2026-12-01-fragment-backed-framing-contract.md),
APPROVED at ce159faa, merged; ADR-0036 setup copy A. Raw coordinate traversal
only: no framing, encoding/projection, join, record/revision qualification or
registry activation. Existing text_range semantics are preserved.

Propose OwnedSetupSequence::text_source() returning SetupTextSource<'s>, with
private actual sequence borrow. Expose sequence(), text_len(), text_range(Span)
and located_bytes(). The range method delegates existing checked traversal;
no public constructor, caller-supplied source/count, copying or normalization.
Located bytes are (assembled offset, &'s u8), walking the original pair/text
iterators once and skipping empty buffers. Cursor has fixed inline state,
fused exhaustion and metadata-only Debug; no allocation or per-byte restart.
A checked advancing offset is bounded by the sequence's already checked total
text length. It must never silently turn overflow into EOF. Range errors stay
original request plus actual length; source and map owners remain charged once.

Source/byte lifetimes borrow the actual sequence, not a temporary view control.
No mutation/adoption while borrowed; no byte/reference may outlive the owner.
Empty sequences retain actual object identity, not empty-buffer sentinels.
Packet-map ordinals stay in the unchanged sequence, including empty pairs.
The view exposes no new packet authentication, record identity or eligible N.

Tests first in setup_text_ranges: all 512 partitions of a literal 10-byte
BOM/control/high-byte/delimiter fixture with empty pairs interleaved; independent
original-buffer pointer and absolute-offset oracle; all 66 ranges per partition;
empty-owner identity, adjacent equal buffers with distinct pointers, bad bounds,
fused replay and fixed-size compact/pretty Debug over 1 MiB opaque bytes.
Compile-fail lifetime/mutation examples accompany the public source method.
No new L3 marker from this source primitive; existing registry artifacts fixed.

A2 will add cross-buffer framing/marker inspection; A3 managed frame metadata.
Per copy-plan step 4, A3 or its measurement follow-up must report actual region
Vec bytes and allocation count separately from required setup-text copies and
other zero-copy payloads, within timed traversal. No threshold or new dependency.
