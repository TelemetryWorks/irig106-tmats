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

## Validation

Tests/design committed first (5b1d144e); focused run failed with only the expected
missing text_source API before production. MSRV 1.85 full workspace/all-features:
628 passed, including all five setup_text_ranges tests and seven workspace
library doctests (two new compile-fail, one new positive). Stable Clippy all
workspace targets/features and rustdoc with warnings denied pass. Formatting,
trace freshness, relative file links and diff whitespace pass. No new markers;
coverage stays 28/487. No manifest/dependency, workflow/job-name, source registry,
comparison document or checkpoint hash change. Native validation makes no local
i686 claim; existing CI jobs are unchanged.

Eleven compiled mutants were killed by the full setup_text_ranges target with
no name filter: offset +2, reported offset +1, offset reset per buffer, empty
buffer treated as EOF, skipped following pair, omitted high bytes, omitted
controls, false text length, widened range, and source/cursor Debug payload
leaks. Production source was restored. No large memory request or runtime byte
copy is introduced by this API. The checked offset cannot overflow on a valid
sequence: adoption proved total length fits usize, the private cursor starts
at zero, and yields each stored byte once. The expect asserts that internal
invariant rather than silently turning impossible overflow into ordinary EOF.

The source stores the actual sequence reference, including for empty owners.
Cursor/range values borrow the sequence directly and may outlive temporary
view controls, while the compiler excludes mutation or dropping the owner.
Packet mappings/empty pair ordinals are unchanged. A1 establishes raw source
origin and forward access only; A2/A3, real record production and semantic
counter migration remain separate, with all owner review gates intact.


## #221 review seam fixture correction

Reviewer requested a test-only correction at 670fb1ee: the original partition
fixture placed an empty pair at every seam, so it did not exercise directly
adjacent nonempty buffers. The corrected oracle runs all 512 partitions under
four empty-insertion layouts (none, all, alternating and inverse alternating),
2,048 layouts total, with the same exact offset/pointer and 66-range checks.
The repeated-buffer case is now [ab, ab, empty, ab], with distinct original
pointers checked between pairs 0/1 and 1/3. Production remains unchanged.

Delta validation: MSRV 1.85 setup_text_ranges passes 5/5. A compiled M5-style
mutation dropping the first byte only at directly adjacent nonempty seams is
killed by both corrected fixtures; production restored byte-identical to
670fb1ee. Formatting, diff whitespace and trace freshness pass. No production,
marker, workflow or registry artifact changes. The optional allocation-counter
fixture is not added; the reviewer's independent zero-allocation probe is
supporting evidence, not a new test claimed in this tree.


Independent delta review: #221 APPROVE at dbfa7818869c8821708e7144bb373ba8e7315c96,
now merged. CI 46545541039 passed 12/12 and CodeQL 46545534516 passed 3/3.
Reviewer killed M5 and narrower M5b on the adjacent-buffer fixtures, with unit,
integration and doctest targets run separately. No open items; production stayed
byte-identical to 670fb1ee. Continue with [A2](2026-12-01-sequence-framing.md).
