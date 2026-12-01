# Private setup transition preview (#224 B1a)

Tests/design first. Authority: [#224 construction contract](2026-12-01-mapped-setup-candidate-contract.md)
APPROVE d7f55be6, merged; INT-011 and signed damaged A, 106-24R1 Ch11
§11.2.1.1 f p.11-8 / §11.2.7.2 pp.11-50–51. Private factoring only, no new
packet/phase interpretation, source authentication or record eligibility.

Extract Copy JoinState and JoinPreview within setup_stream, crate-private only.
Keep the explicit channel, first/last/first-stop/first-unknown and same-channel
unavailable flag in that state. Preview consumes a Copy scalar state and original observation/scope,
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

## Validation

Tests/design first at 1aed915b. New public stream fixtures passed against the
original production implementation (16/16 setup_stream). The private unit red
run failed only on the absent JoinState helper. The private spelling now binds
the explicit channel at construction, so previews cannot accidentally receive
a different owner channel; this adds no public API or new channel inference.

MSRV 1.85 full workspace/all-features: 656 passed, including 122 library units,
16 setup_stream tests and all existing doctests. Stable workspace Clippy all
targets/features and rustdoc with warnings denied pass. Fmt, trace freshness,
338 relative Markdown file links and diff whitespace pass. No new marker;
coverage remains 28/487. No library export, registry/comparison/checkpoint,
manifest/dependency, workflow or required job-name change.

Eighteen compiled mutants killed with full lib plus setup_stream, setup_join
and owned_setup_fragments integration targets, --no-fail-fast and NO name filter.
They installed state before DATA validation, omitted successful/non-appending/
observer state installation, stopped other channels, lost same-channel barriers,
made unknown channel permanently blocking, compared continuity from the first
fragment, broke wrap, lost known stops or unknown evidence readings, overwrote
first/stop/unknown witnesses, failed to advance last, started non-setup packets,
recorded pre-start barriers or appended Unavailable. Sources restored. Existing
256-successor/42-guard/full-wrap oracles remain unchanged and passing.

A temporary native layout probe comparing the old scalar layout to the new
stream found 552 bytes for both; it was removed before the full suite. This is
supporting native evidence, not a public ABI/size promise or local i686 claim.
Managed inventory still uses the actual enclosing type size and actual text/
slot capacities; existing bounded lib CI retains its pointer-width charge seam.
No text allocation/copy or ledger policy was added by previewing scalar state.

Both #224 documentation nits are folded in its contract: INT-039/046/053 and
per-copy QM identity remain separate from governance, and other-channel
provenance remains in the host's charged returned-event history. B1b's complete
mapped/text/map/receipt transaction and B1c exposure remain future work; this
refactor creates no receipts, authenticated record, closure or eligible N.


Independent review: #225 APPROVE at 6a78e2ecb89a0c80eb7ed33b26604d455fe25761,
now merged. CI 46553031258 passed 12/12 and CodeQL 46553026393 passed 3/3.
Reviewer differential probes found base/head equal across returned events/errors,
witnesses, retained text/capacities, ledger/inventory and Debug, including long
wrap/recovery histories; supporting evidence, not committed tests. Of 21 reviewer
mutants, 20 were killed and the pre-existing stopped-Debug-constant mutant
survived. The next slice's exact stopped/unknown Debug assertions now pin that
field without changing production SetupStream. B1b begins with
[prepared mapped-fragment factoring](2026-12-01-prepared-mapped-fragment.md).
