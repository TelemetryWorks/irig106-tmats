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
