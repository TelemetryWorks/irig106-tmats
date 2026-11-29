# Bounded Rust Debug for raw document and scanner views

Scope: resource hardening of existing diagnostic traits, following the bounded
Debug pattern reviewed in #130/#131 and later lookup/sequence wrappers. ADR-0003
keeps original owned bytes; ADR-0039/L3-CLI-073 require explicit report data, not
Rust Debug serialization. This chooses no report schema, byte escaping, finding
severity, CLI output rule, interpretation or new numeric resource policy.
Existing INT-035/036/037 framing, locations and projections remain unchanged.

## Reproduction and change

At the tests-only commit, `cargo test -p irig106-tmats --test bounded_raw_debug`
failed all three tests. TmatsDocument Debug printed its source byte array and
all framed-region metadata. Derived raw/scanner/projection Debug similarly
printed original source/raw slices (sometimes more than once). A capped test
formatter rejected large output without building a huge diagnostic string.

Nine manual implementations now emit a fixed set of stored scalar metadata:

| Type | Debug fields |
|---|---|
| TmatsDocument | source_len, region_count |
| RawItem | raw_span, code_name_span, value_span |
| RawItems | source_len, remaining_regions |
| ByteProjection | raw_span, window_start, window_len |
| FramedRegions | source_len, cursor |
| FramingFindings | source_len |
| NonAsciiFindings | source_len, cursor |
| CharacterFinding | kind, field_kind, field_span, span |
| CharacterFindings | source_len, pending_count |

Lengths/cursors come from stored values or O(1) slice/vector lengths; pending
count inspects at most the three inline slots. No formatter walks source bytes,
regions, projection bytes or finding locations. window_len describes the raw
trimmed window, including internal omitted bytes; it does not claim the number
of surviving projected bytes. None fields remain None. No payload, dynamic name
or pending finding array is formatted. Standard formatter errors propagate.

The fields are diagnostic implementation detail, not a stable wire format.
This does not promise every public Debug in the crate is globally bounded:
other explicit metadata containers may show their metadata. The nine types here
never dump payload or a source-size region list. Explicit raw bytes, labelled
lossy/Latin-1 display requests, locations, scanning and replay remain available
with their existing semantics. No constructors, storage layout, ledger charge,
lookup outcome or ownership changes.

## Verification

Exact string oracles pin the metadata for a literal 11-byte fixture, including
raw-only material and projection edge omission with original coordinates.
Formatting scanners before/between calls preserves expected next regions and
pending NUL locations. Raw pointers, bytes, projection correspondence and replay
are checked. A 1 MiB value plus 4,096 empty regions tests normal and alternate
Debug for all nine types through a 512-byte capped sink. That cap is a TEST
oracle, not a new product budget or CLI truncation threshold. The test also
formats a finding borrowing the large field, preventing a hidden per-field leak.

Local mutation probes inserted one source/raw payload field in each manual
implementation: all nine variants compiled and were KILLED by the focused
regression tests. Source files were restored after each probe. These are
maintainer checks on stable aarch64, not an independent review or a claim of
exhaustive mutations. No dependency or workflow/job name changes; #157's owner
storage answer and inactive source rows remain untouched. No new L3 marker;
trace remains 26/487, without a parser/assembler/renderer acceptance claim.
