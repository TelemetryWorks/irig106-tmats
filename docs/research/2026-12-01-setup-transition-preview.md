# Private setup transition preview (#224 B1a)

Tests/design first. Authority: [#224 construction contract](2026-12-01-mapped-setup-candidate-contract.md)
APPROVE d7f55be6, merged; INT-011 and signed damaged A, 106-24R1 Ch11
§11.2.1.1 f p.11-8 / §11.2.7.2 pp.11-50–51. Private factoring only, no new
packet/phase interpretation, source authentication or record eligibility.

Extract Copy JoinState and JoinPreview within setup_stream, crate-private only.
Keep first/last/first-stop/first-unknown and same-channel unavailable flag in
that state. Preview consumes a Copy scalar state and original observation/scope,
produces a prospective state plus original event/check, and allocates nothing.
The unchanged SetupStream release path uses it, retaining its own existing
text owner. No public exports, constructor/from_parts, receipt or mapped owner
is added; B1b/B1c still need independent implementation/review.

observe_intervening installs its preview immediately as before. Fragment append
previews once; non-appending events install state/return BEFORE prefix/length/
DATA or budget checks, preserving existing behavior. Started/Joined validates
and admits text exactly as before, then installs the preview only after success.
A failed prefix, extent or text admission leaves all prior state and bytes.

Keep known-failure precedence, last-fragment +1 with wrap, sticky known stops,
unknown-channel finding after recovery, and the separate unknown same-channel
barrier. Do not add initial-fragment requirements or turn unavailable into EOF.
Managed inventory still charges the actual full enclosing SetupStream plus
embedded text capacities once; Debug keeps its old fields and bounded metadata.

Oracles: 2,187 literal channel/guard combinations with first/last/check evidence,
pure previews, unknown recovery vs same-channel barrier, pre-start behavior;
public non-appending paths ignore irrelevant damaged DATA even with no budget
headroom; all three first-admission refusal causes preserve empty witnesses and
permit explicit retry. Existing 42 false/unknown join pairs, 256 successor table,
all setup_stream cases, text accounting and source-owner suites remain in force.
