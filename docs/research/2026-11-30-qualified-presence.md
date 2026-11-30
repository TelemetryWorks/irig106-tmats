# Record-gated presence (composing slice)

Authority: owner-signed INT-031/034/042/048, the independently approved development
analyses [assembly](2026-11-28-assembly-governing-development-analysis.md) and
[presence](2026-11-28-effective-presence-basis-development-analysis.md), and the
coordinator's explicit post-#180 instruction (2026-11-30). This composes existing
rules; it neither classifies assembled records nor selects a governing record.
The T-x\ID fixtures use 106-24R1 Ch9 Table 9-3 p.9-18 (AN1 condition), as in #180.

A semantic answer, including the plain known-false accessor, requires supplied
INT-034 Complete evidence AND INT-048 non-Ambiguous evidence. Unavailable evidence
blocks. The sole exception is an explicit per-query labelled INT-031 ambiguity
acceptance; it still requires Complete text with no retained cut facet. No policy
or label is remembered on the document. It supplies no governing/takeover proof.

The context separates completeness from ambiguity: Complete means the supplied
INT-034 completeness facet, not an upgrade of the aggregate Ambiguous outcome.
The host must bind those facts to this document/revision, retaining provenance.
A retained cut (including leading loss despite a final semicolon) always blocks.
Unavailable source, open/provisional records and unproved completeness block.

The query also inspects its actual bytes as a NEGATIVE safeguard: empty, padding-
only and terminated empty/layout regions have no substantive attributes (Q25);
a final non-layout byte other than ';' exposes a cut suffix. Neither may be
promoted by an erroneous supplied Complete fact or an ambiguity opt-in. The
layout set is exactly SP/00–1F/7F; high bytes are not padding. A valid boundary
is necessary, never proof of closure, continuity, source availability or no
leading loss. Invalid/unknown/present-empty attributes are not filtered out.

The qualified result retains the complete diagnostic summary and supplied facts.
After qualification, raw Present/Absent become semantic Present/Absent; confirmed
damage and unfinished analysis both withhold a semantic bool (CannotEvaluate),
with their distinct diagnostic status still accessible. Before qualification,
EVERY raw result, including a known exact item, is CannotEvaluate. Negation only
complements qualified known answers. Existing raw booleans acquire explicit
`diagnostic_` names; the plain accessors exist only on the qualified result.
Operational errors remain typed errors, never a partial qualified answer.

No allocations, copies, ledger mutations, registry activation, repaired data,
defaults, scalar resolution, linked-scope binding, schema or governing adoption
are added. Context, report, label and backing retention still need the same host
aggregate accounting. Source facts are explicit caller assertions, not fabricated
assembler proof; unavailable linked scope/registry/basis is not cured here.
No L3 completion or intensive-coverage claim. Existing owner holds remain.

Tests specified before implementation and now executable: complete/ambiguous/unknown/cut truth table
for present and absent text; cut unrelated EOF suffix, empty/padding/empty-region
bodies even with supplied Complete; every boundary-layout byte and high-byte
counterexamples; retained leading cuts; labelled per-query opt-in and no leakage
to later strict calls; known-only negation; diagnostic evidence/pointers/replay
and budget unchanged; metadata-only Debug and request/marker guard propagation.

The literal record-facet table gives 144 source/policy cases, plus all 256 final
byte values against a literal boundary-layout set. Twenty compiled mutation
probes are killed: omitted record/cut/boundary gates, strict/unknown ambiguity
accepted, ignored opt-in, discarded no-substantive check, first-terminator or
high-byte-padding shortcuts, blocked booleans/negation, lost/unguarded labels,
metadata Debug leakage and uncertainty coerced into absence.

Final local validation: 392 workspace tests pass, formatting and trace checks
pass, and Clippy/rustdoc pass with warnings denied. The three newly tested INTs
(031/034/048) are now traced to these narrow adapter tests; their full record
classification/development-intensive coverage remains pending. L3 coverage stays
26/487. No manifest, dependency, workflow or required job name changes.

Follow-up to independent #181 review: the high-byte-only body fixture now sweeps
80–FF with three literal endings, pinning the reported text boundary separately
from semantic CannotEvaluate. The review's Q11 mutant (high bytes counted as
non-substantive) is killed. This preserves INT-034/Q25's exact layout definition;
no classifier or semantic authorization changes.
Local follow-up validation: all 393 workspace tests and 25 Python tests pass;
formatting, Clippy with warnings denied, trace and diff checks pass. The three
focused mutation probes are killed. Runtime/source-row behavior and existing
L3 coverage are unchanged; owner review remains pending.
