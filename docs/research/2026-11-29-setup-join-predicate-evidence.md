# INT-011 join-predicate evidence before stream/provenance integration

Authority: approved INT-011 and its owner reconfirmation (2026-11-23), the
owner-accepted #99 assembly/governing analysis, L3-CH10-009/010/011, INT-049
and the separate INT-045 phase boundary. Sources: 106-24R1 Chapter 11 section
11.2.7.2 / Figure 11-34 p. 11-50 (Format-1 fragments and n+1), section
11.2.1.1 f p. 11-8 (per-channel sequence, FF to 00). No new wire decoder,
profile rule, phase/seal choice, precedence for completeness or owner choice.

This is a small joining prerequisite after the #149 owned-retention mechanism.
`check_setup_join` compares explicit scalar observations and context, retaining
both input tuples and all predicate readings in an immutable Copy value.
It is not a packet-facts schema or a replacement for PacketInfo. The adapter
must separately establish the association, applicable reviewed binding, original
raw CSDW/source provenance and unchanged core integrity evidence. The helper
accepts no PacketBuf or owner and adds no core/types dependency.

## Assessment boundary

For the same channel, fields must establish both literal data types as 0x01,
sequence +1 modulo 256 and literal decoded FRMT/RCCVER agreement. Host context
must establish the same reviewed binding and candidate phase and the absence
of a same-channel intervening packet. No SRCC, digest, integrity, timestamp or
channel-0 conformance guard is added. XML-format equality can satisfy these
predicates without claiming XML support or completeness.

A known different channel gives OtherChannel, never an instruction to stop the
compared channel. Unknown channel identity remains Unavailable, not different.
For a known same channel, any known failed guard gives NotJoinable even when
another guard is unavailable: each established INT-011 barrier is sufficient.
Otherwise missing field/context evidence gives Unavailable; all guards true
gives Joinable. Every failed/unavailable reading remains separately visible.
These are predicate results only, not completeness/governance classifications
or publication commands. None never compares equal to None or becomes a
guessed zero/false. An unavailable conjunct cannot erase a known false one.

A host must observe same-channel interruptions even when a setup-only view
would hide them or a later sequence wraps to +1 again. Other-channel traffic
alone is not such an interruption. Eligible time closure on any channel is
still INT-045's separate phase layer; a same-phase assertion must not bypass
that layer. The helper establishes neither context assertion itself.

No allocation occurs. If retained as provenance/control, the containing owner
must charge these inline scalars; this is not a free-retention exception or
ledger admission. All original packet/body/source metadata remains separately
owed by the owning adapter, with no reinterpretation of checksum/trust evidence.

## Independent tests and remaining work

A literal 256-entry successor table checks all 65,536 sequence pairs, including
FF to 00. Literal FRMT/RCCVER pair cases, every input type byte on either side,
known interruptions and profile/phase boundaries have separate negatives.
Every unavailable input/context is tested, including both operands absent.
Foreign-channel observations remain OtherChannel even with unusable fields;
nonzero setup channels can satisfy the join predicate. An all-readings oracle
pins multiple false/unavailable predicates alongside unchanged input tuples.
All 42 distinct failed/unknown guard pairs pin the false-before-unknown
precedence, preserving every reading and input tuple. The type is Copy/Send/Sync
and Debug has bounded scalar output.

These are prerequisites for planned TEST-DATA
`assembly_governing_analysis_known_interruption_survives_rollover`,
`assembly_governing_analysis_csdw_not_rules_equivalence` and per-channel tests.
No new L3 acceptance marker: trace remains 26/487. INT-011 intensive integration
coverage is not complete. Next slices must track actual per-channel observation
state, atomically pair retained owned text with original source mappings and
facts, and preserve approved start/join/stop and phase evidence. This slice
does not append text, charge stored evidence, map source bytes, infer EOF,
classify Complete/Incomplete/Ambiguous or adopt a governing setup.
