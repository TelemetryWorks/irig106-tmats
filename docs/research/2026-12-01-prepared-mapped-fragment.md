# Prepared mapped fragment kernel (#224 B1b, first factoring)

Tests/design first. Authority: [#224](2026-12-01-mapped-setup-candidate-contract.md)
APPROVE d7f55be6, merged, permits splitting B1b private building/accounting before
public candidate exposure. Existing #153 mapped-copy and #225 transition-preview
contracts stand. No new packet/profile/semantic or record rule is introduced.

Factor a crate-private PreparedSetupFragment borrowing the actual current
Format1Data view and one immutable SetupProvenanceInput slice. Validate the
single-input/text-length association, then the existing reported prefix and
mapping geometry before allocation. Keep the public admit prefix-before-geometry
priority. Prepare owns no text, map Vec or core credit; it borrows current input
only. Avoid self-references by borrowing the caller's input array as the existing
PreparedProvenance does; do not store a reference into an owned inline array.

planned_heap_bytes is text length + planned map heap, excluding the entire pair
inline and all nested headers. build(expected DATA view) is unadmitted, private,
and callable only after the enclosing caller reserved its full transaction.
It refuses a substituted equal-content DATA view at the source-bearing seam,
then builds the existing map and exact one-copy text from the original view.
Output is owned and has no DATA/input lifetime; input borrows end at the call.
Association checking is not authentication of host facts or a core adapter.

Use this kernel in the existing ProvenancedSetupFragment::admit release path.
That standalone caller still adds its complete inline once, reserves before
building, checks pair consistency, reconciles actual capacity and publishes only
after commit. Preserve all existing refusal variants, source coordinates,
allocation order, warning/byte retention and public signatures. Expose only a
crate-private actual heap inventory for the later enclosing slot owner; public
managed_bytes still includes the standalone inline. No public from_parts or
builder hook, separate admitted-pair handoff, implicit retirement or second copy.

Old private accounting oracles may retain a test-only parts adapter, explicitly
forming the new heap plan from their independently supplied text/metadata cases.
Keep independent expected sizeof/capacity charges, every old refusal test and
all public owned-copy/provenance/sequence suites. New private oracles pin exact
plan/output heap exclusion, empty input, prefix/geometry priority and foreign
DATA association. B1b's pair/receipt growth peak transaction and B1c exposure are
still outstanding; this factoring cannot claim either complete.

## Validation

Tests/design committed first at 14c54e01. The new stopped-stream Debug assertions
passed against the original production stream (16/16 setup_stream); private
kernel tests initially failed on the missing prepared type. MSRV 1.85 full
workspace/all-features: 660 passed, including 126 lib units (four new preparation
oracles) and all unchanged public ownership/source suites and doctests. Stable
Clippy all workspace targets/features and rustdoc with warnings denied pass.
Fmt, trace freshness, 346 relative file links and diff whitespace pass. No new
marker; coverage stays 28/487. No public export, dependency/manifest, workflow/
job-name, registry/comparison/checkpoint or production setup_stream change.
Native validation makes no local i686 claim; the existing bounded lib job
includes the new heap-add overflow assertions and old preflight integer seams.

Nineteen compiled mutants are now killed, using full lib and provenanced_setup,
setup_provenance, setup_sequence and setup_stream integration targets with
--no-fail-fast and NO name filter. They omit plan text/map, add plan inline,
omit actual text/map, charge text len rather than capacity, omit standalone
inline, remove source-pointer checking or substitute value equality, accept
multiple inputs, omit data/input length or prefix checks, build before reserve,
commit planned, drop each of four pair-consistency guards, or hard-code Debug
stopped:false. Sources restored. The multiple-input mutant initially survived
because its fixture also had a bad length; both inputs are now independently
valid, and that compiled mutant was re-run and killed before the full suite.

The old parts/corruption tests use a test-only adapter to provide their original
text/metadata cases to the new heap-plan admission helper. Their independent
expected charges and refusal/capacity oracles are preserved. Production has no
parts constructor or external custom builder. The shared validation is used by
both unadmitted build and standalone publication; an individual redundant check
on naturally valid output is not claimed independently falsifiable.

Temporary DATA identity is checked before map/text construction; it is not
packet authentication. Prepared input borrows are consumed while the caller's
current source remains available. Returned pair ownership has no DATA/input
lifetime and takes no core credit. No full coupled pair/receipt growth admission,
state publication, record eligibility or semantic N is added in this factoring.


Independent review: #226 APPROVE at de76264d4877d2fd99b4434df0ce066dadd61a83,
now merged. CI 46555395030 passed 12/12; CodeQL 46555390768 passed 3/3.
Reviewer differential comparison found base/head results and ownership/adoption
accounting equal in 1,000,000 cases (supporting evidence, not committed tests).
Of 19 reviewer mutations, 17 were killed; unreachable ActualCapacity overflow
phase and the then-redundant builder-side validate_pair call survived. The
[B1b enclosing kernel](2026-12-01-coupled-candidate-kernel.md) now explicitly
validates AFTER its builder and pins all four pair conditions with malformed
private output, so it never depends only on the prepared builder's guarantee.
