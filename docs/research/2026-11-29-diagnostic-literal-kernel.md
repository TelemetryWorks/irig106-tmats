# Diagnostic literal compatibility kernel

Authority: owner-approved INT-042 (2026-11-23) and owner-accepted #90 analysis.
106-24R1 Chapter 9 §9.5.1 a p.9-6 separates specification from value validity;
Table 9-3 T-x\AN1 p.9-18 uses the scoped T-x\ID is-specified condition. The
high-byte/EOF compatibility rule is the explicit owner clarification in INT-042,
not an inferred standard grammar. Its source/binding gates are unchanged.

Implementation scope: one already projected diagnostic literal component, compared
with one explicit nonempty ASCII-alphanumeric target literal, case-insensitively.
Readable bytes must appear in order with no implicit gaps. Each maximal high-byte
run represents zero or more unknown bytes. A caller-established EOF suffix may
lack its unread tail. Terminated components must match the entire literal.
Controls must already have been omitted under INT-036; the kernel refuses them
rather than adding another projection. Internal SP remains readable and cannot
be deleted to force a match. Invalid targets are typed request errors.

This pure slice-to-slice kernel supplies diagnostic compatibility only. It does
not consume a document, apply INT-037's whole-document marker guard, discover
related names, infer parents/component splits, authorize scoped evidence, prove
presence/absence or produce repaired/exact keys. Callers must establish all those
preconditions separately. A high run that may hide separators remains unassigned
under INT-040; this kernel cannot choose an alignment. Empty EOF remainder can
be compatible but does not by itself establish any related damaged observation.

Algorithm: bounded two-cursor glob-star matching with the most recent high-byte
run as the only retry point. A retry consumes one more target byte; no possible
replacement strings or scope completions are constructed. Consecutive high bytes
are collapsed as one run. State is constant size, allocation-free; worst-case
work is O((observed length + 1) × (target length + 1)), not exponential. No throughput bound
or global parser CPU claim follows. Inputs remain immutable and results contain
no source bytes. Error offsets are relative to the supplied slice, not source
locations; the eventual scoped caller must retain source provenance separately.

Verification: literal owner-analysis cases I<FF>, I<FF>D, ID<FF>, D<FF>I,
no implicit gap, EOF prefixes, and multiple readable stretches; independent
small-grid dynamic-programming oracle over generated inputs; all control-byte
refusals and target validation. Pin the #166 range-rule Debug string as a separate
nit. No L3 acceptance marker: L3-VAL-012 still requires scoped damaged evidence
and unknown separator/parent handling. No registry row activates or owner-held
work resumes; #157 remains held. Intensive tests stay pending.

Four tests now cover the literal examples, all 128 high bytes, long repeated
readable/high-run stretches, all raw control refusals and target validation.
The independent reachability-grid oracle checks 24,880 generated input/target/end
combinations. Nine compiled local kernel mutants were killed: 0x80 excluded,
case-sensitive or one-sided case comparison, EOF disabled or allowed to erase
contradictions, retry disabled, readable tail dropped, controls accepted and
fixed one-byte run expansion. The #166 X7 range-Debug omission is also killed
by the added exact assertion. These are maintainer stable-aarch64 probes, not
independent review or intensive completion. Requirements remain 26/487.
