# Raw framing across owned setup fragments (#220 A2)

Tests/design before production. Authority: #220 APPROVE ce159faa, #221 APPROVE
dbfa7818, both merged; [storage contract](2026-12-01-fragment-backed-framing-contract.md),
INT-035/037 and 106-24R1 Ch9 §9.4.1/9.4.2 p.9-2. This implements raw framing
and marker inspection only, not a joined/Complete record or semantic lookup.

SetupTextSource::framed_regions returns SetupFramedRegions, a fused borrowed
cursor yielding Result<FramedRegion, SetupFramingError>. Walk the A1 located
bytes once; carry region start and the first colon across every buffer boundary.
Only literal semicolon closes a region. Keep empty and missing-colon regions;
EOF suffix remains raw-only despite a colon; do not trim layout or high bytes.
Use a private checked FramedRegion constructor; no public from_parts or syntax
tag. Existing contiguous scanner and public results remain unchanged.

The cursor has no public constructor, callback or source substitution. Checked
arithmetic/inconsistent cursor state yields a typed error and terminates the
cursor, never successful exhaustion or a partial successful aggregate. It stores
only fixed inline controls, no source copy, allocation or ledger mutation. A3
must withhold its whole owner on any such error. Public range access continues
to borrow original byte buffers in assembled coordinates.

check_leading_encoding_marker reads at most four original assembled bytes into
a four-byte stack prefix, then uses the existing INT-037 signature helper. It
never skips layout or strips per-fragment prefixes. This bounded prefix is not
another setup body copy. Raw framing remains available under a marker; later
semantic adapters must guard before interpretation. Preserve original marker
span and shared-prefix FF FE behavior without deciding UTF-16 versus UTF-32.

Oracles: literal A:b:c;;BROKEN;Z: descriptors over all 32,768 partitions, both
adjacent-nonempty and all-empty-separated layouts; independent split-based
punctuation oracle plus unchanged contiguous path; all marker signatures,
short prefixes, layout-before/later markers over every partition; bounded Debug
on 1 MiB opaque suffix. Lifetime examples must reject escaping/mutating the
source while a framed cursor is live. Private integer/source-corruption seams
pin typed failure rather than EOF. No new L3 marker or record/registry claim.

## Validation

Tests/design committed first at 205e7697; the red run failed on the missing
source methods. MSRV 1.85 full workspace/all-features: 637 passed, including
112 lib units, four new integration tests and nine library doctests (two new
compile-fail source/mutation examples). All 65,536 literal layouts pass. Stable
workspace Clippy all targets/features and rustdoc with warnings denied pass;
fmt, trace freshness, 385 relative file links and diff whitespace pass. No new
L3 markers; coverage remains 28/487. Only existing INT-035/037 trace rows gain
tests. Registry/source/comparison/checkpoints, manifests, dependencies and
workflows/job names are unchanged. Native checks do not claim local i686;
the existing required job runs the bounded integer lib seams unchanged.

Fourteen compiled mutants killed; the harness selected the full lib and each
of sequence_framing, legacy framing, encoding_marker and setup_text_ranges
with --no-fail-fast and NO test-name filter. It covered last-colon selection,
wrong delimiter, skipped empty region, dropped EOF suffix, fabricated EOF
components, ignored short source, swallowed/repeated errors, colon-span offset,
colon at the terminator, omitted zero/layout prefix bytes, a three-byte prefix
limit and skipped first byte. Sources restored. Literal and independent
split-based oracles assert expected coordinates, not newly generated Rust.

Operational scan errors are defence against inconsistent private state, not
classifications of malformed source or a way to manufacture a cut/EOF. The
region-construction helper is crate-private, has no source identity and is not
an active rule or public from_parts path. Contiguous framing and encoding code
paths remain unchanged; only the checked constructor is added to FramedRegion.
No full setup text copy, payload allocation, ledger mutation or semantic access
is introduced. A3 still must reserve retained metadata before building and
withhold the complete owner on any scan/validation failure.


Independent review: #222 APPROVE at a910b4f1ad5a0c4462b3c5db89ec8b891d9ff45a,
now merged. CI 46547377864 passed 12/12; CodeQL 46547373403 passed 3/3.
Reviewer ran 21 compiled mutants with separate unit, integration and doctest
invocations; all killed. Independent all-partition framing and marker probes
are supporting evidence, not additional committed tests. No blocking item.
[A3](2026-12-01-admitted-setup-frames.md) integrates Display/Error for the scan
error because it now surfaces through a managed-owner admission error.
