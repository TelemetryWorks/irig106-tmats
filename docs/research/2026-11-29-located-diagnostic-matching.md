# Matching located diagnostic components

Authority: owner-approved INT-036/037/042, accepted #84/#90 analyses, and the
reviewed #167–169 diagnostic kernel/name/EOF views. No new interpretation,
registry definition, scope inference or presence semantics is selected.

Planned interface: DiagnosticNameProjection::component_literal_compatibility
accepts a raw component Span, explicit nonempty ASCII-alphanumeric target and
DiagnosticLiteralEnd. It validates the ENTIRE requested span inside the original
raw name, then intersects with the already established whole-name projection
window. It omits controls without trimming the selected component again.
Readable internal SP remains a contradiction. A valid empty range is allowed;
Compatible for an empty EOF remainder does not itself establish related damage.
Outside-name requests, including value/colon ranges, are typed request errors,
never silently clipped into a successful/incompatible match.

The end mode and component selection are caller-established diagnostic context,
not inferred by this method. Framed names/colon-bounded EOF names use Complete;
only an actual unfinished name remainder may use EofSuffix. No packet/block
boundary supplies that authority. A high run possibly hiding separators remains
unassigned under INT-040; this method cannot validate a guessed component split
or parent alignment. It returns relevance only, not a key or presence verdict.
The existing view's whole-document marker guard remains in force.

Refactor plan: share the #167 matcher over a crate-private finite fused iterator
with shallow Clone cursor state. Slice input and projected component input use
the same kernel and retain full target/control validation before EOF shortcuts.
A retry stores the borrowed cursor after the most recent high run, not a copied
projected byte list. Allocation-free, constant auxiliary state and polynomial
worst-case work; no replacement/scope enumeration. Public slice API is unchanged.

Verification plan: literal framed/EOF cases, internal-SP and bounds refusals,
retained source/semantic guards; generated projection plus independent DP oracle;
all existing #167 oracle/refusal tests after refactoring. No L3 marker: related
family, readable-parent and unknown-separator handling/scoped presence still
remain. Registry rows stay inactive and #157 remains held.
