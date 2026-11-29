# irig106-tmats

Library scaffold for the documentation-first TMATS redesign. Current
APIs are the workspace version constant, checked raw byte `Span` ranges and
owned `TmatsDocument` source/item storage. `copy_source()` retains arbitrary
bytes once plus ordered literal frame spans, with fallible allocation;
it is not semantic parsing or a validation result.
`write_to()` replays that original source through a supplied writer without
normalization, flushing or a conformance claim.
`eq_ascii_case_insensitive()` compares supplied byte sequences only, with no
trimming, decoding or field interpretation.
`framed_regions()` borrows literal raw regions and delimiter/component spans;
it does not interpret names/values or establish a usable setup.
`framing_findings()` separately exposes located framing findings and merged
empty/layout-run information notices, without repairing source or rendering.
`check_leading_encoding_marker()` guards against the INT-037 leading
signatures without stripping or decoding bytes. A successful guard check
means only no listed prefix, not valid ASCII or usable semantic data.
`code_name_projection()` / `text_value_projection()` borrow raw ranges,
omit controls for text and retain source offsets; only name-edge spaces are
trimmed. Marker/high-byte guards refuse without decoding. Projections are
not validated field results, numeric parsing or display rendering.
`character_findings()` adds internal-name omission and per-field NUL
information notices with exact locations, without guessing encoding or
qualifying fields. Raw-only regions and EOF suffixes remain non-fields.
`non_ascii_findings()` locates all retained high-byte runs except the
recognized leading-marker prefix; no bytes are removed or decoded and
field qualification remains separate.
`raw_items()` borrows the stored physical region sequence and original
name/value slices without rescanning or allocating. Stored frames use three
usize words; construction pre-counts them for one fallible metadata reservation.
`storage_inventory()` reports actual retained capacities with checked byte
totals. It does not enforce an aggregate budget or measure allocator/RSS use.
Its explicitly named lossy/Latin-1 decoders are diagnostic display requests,
not semantic acceptance; guards, raw bytes and replay remain unchanged.
`RawItem::is_standalone_comment()` recognizes only the whole projected name,
with encoding guards and unchanged raw data/findings. It does not validate
a value or record, or create a group occurrence/path.
`RawItem::group()` recognizes the baseline group identifier with guards,
retaining raw spelling/unknown material; it does not validate the rest of
a name or define private H/V/X grammar.
`index_token(span)` exposes borrowed canonical decimal-index identity for
a caller-selected position; it omits controls but never trims SP, and does
not parse numeric field values or provide full key/registry/range validation.
Tokens offer a located noncanonical-spelling information notice and checked
optional u64 conversion; conversion never determines equality/hash or range validity.
`RawItem::match_name()` matches an entire guarded name against explicit
reviewed-definition metadata, with attached borrowed indices and structural
equality/hash. A match validates no value, range or record; unknown/private
grammar and registry selection are not inferred. Capture allocation is fallible.
`NameMatch::noncanonical_findings()` visits every matched index spelling notice
without allocation, retaining duplicates and independent character findings;
it does not group cross-item key collisions.
The physical item sequence is retained; derived-key indexes and ItemIds remain
separate work. Neither item storage nor explicit matching qualifies a record.
Semantic parsing, normalization, registry, time-view and checksum APIs are not implemented. The retired implementation is available at
[prototype-0](https://github.com/TelemetryWorks/irig106-tmats/tree/prototype-0).

The `std` feature is default-on and required; disabling it is unsupported,
not a no_std promise. The library and CLI retain version 0.1.0 in lockstep.
See the [release contract](https://github.com/TelemetryWorks/irig106-tmats/blob/main/docs/RELEASE-0.1.md).

`ManagedBudget` provides the owner-selected configurable 512 MiB default and
checked aggregate charge/release/limit operations. A refused add leaves every
ledger field unchanged; capacity relief never automatically retries it.
`TmatsDocument::admit_source()` connects it to source/region/inline document
charges: preflight before allocation, private build, actual-capacity reconciliation,
and atomic commit or rollback. Input stays caller-owned on refusal for explicit
retry. Documents remain charged until the owner actually releases them, then
explicitly refunds their immutable inventory charge. Thread sharing requires
one external synchronization guard across the entire admission. `copy_source()`
stays unbudgeted. Assembler/shared-owner/Q22 integration remains separate;
there is no allocator/RSS bound or automatic refund/retry promise.
