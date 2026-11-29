//! Reviewed INT-011 predicate evidence only; no dispatch, decoding or retained run.

/// Host-supplied scalar facts for one prospective fragment/observation.
///
/// These are application evidence, not duplicate wire-code types or a PacketInfo
/// replacement. The adapter must establish them through the applicable reviewed
/// binding and retain raw CSDWs, original source locations and core integrity
/// evidence separately. None means unavailable, never zero or a guessed default.
/// No checksum/trust/SRCC/G\\SHA value is a new joining predicate here.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SetupJoinFields {
    pub channel: Option<u16>,
    pub data_type: Option<u8>,
    pub sequence: Option<u8>,
    pub format: Option<bool>,
    pub rccver: Option<u8>,
}

/// Explicit host evidence; the checker does not establish any of these assertions.
///
/// INT-011 requires an available reviewed interpretation binding; INT-049 keeps
/// profile/candidate boundaries distinct, and INT-045 closure is a separate
/// layer. A known same-channel intervening packet remains a barrier even after
/// a full counter wrap. The host must observe ALL packets, not only setup ones,
/// before asserting no_same_channel_intervener=true. Pause/refusal is not EOF.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SetupJoinContext {
    pub same_reviewed_binding: Option<bool>,
    pub same_candidate_phase: Option<bool>,
    pub no_same_channel_intervener: Option<bool>,
}

/// All predicate readings, including failed and unavailable ones, without precedence loss.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SetupJoinPredicates {
    pub same_channel: Option<bool>,
    pub both_format1: Option<bool>,
    pub sequence_successor: Option<bool>,
    pub format_agreement: Option<bool>,
    pub rccver_agreement: Option<bool>,
    pub same_reviewed_binding: Option<bool>,
    pub same_candidate_phase: Option<bool>,
    pub no_same_channel_intervener: Option<bool>,
}

/// Predicate assessment only; no variant proves completeness, truncation or governance.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SetupJoinVerdict {
    /// Do not join this observation to the compared channel, or stop that channel.
    OtherChannel,
    /// All supplied guards are established; this does not apply closure/adoption rules.
    Joinable,
    /// Complete supplied evidence fails at least one guard; all readings stay accessible.
    NotJoinable,
    /// Required fields/context unavailable; never an inferred join, stop or EOF.
    Unavailable,
}

/// Immutable scalar witness of one comparison. No allocation or core ownership.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct SetupJoinCheck {
    before: SetupJoinFields,
    after: SetupJoinFields,
    context: SetupJoinContext,
}
impl SetupJoinCheck {
    pub fn before(self) -> SetupJoinFields {
        self.before
    }
    pub fn after(self) -> SetupJoinFields {
        self.after
    }
    pub fn context(self) -> SetupJoinContext {
        self.context
    }
    pub fn predicates(self) -> SetupJoinPredicates {
        SetupJoinPredicates {
            same_channel: equal(self.before.channel, self.after.channel),
            both_format1: self
                .before
                .data_type
                .zip(self.after.data_type)
                .map(|(a, b)| a == 0x01 && b == 0x01),
            sequence_successor: self
                .before
                .sequence
                .zip(self.after.sequence)
                .map(|(a, b)| a.wrapping_add(1) == b),
            format_agreement: equal(self.before.format, self.after.format),
            rccver_agreement: equal(self.before.rccver, self.after.rccver),
            same_reviewed_binding: self.context.same_reviewed_binding,
            same_candidate_phase: self.context.same_candidate_phase,
            no_same_channel_intervener: self.context.no_same_channel_intervener,
        }
    }
    pub fn verdict(self) -> SetupJoinVerdict {
        let p = self.predicates();
        match p.same_channel {
            Some(false) => return SetupJoinVerdict::OtherChannel,
            None => return SetupJoinVerdict::Unavailable,
            Some(true) => {}
        }
        let guards = [
            p.both_format1,
            p.sequence_successor,
            p.format_agreement,
            p.rccver_agreement,
            p.same_reviewed_binding,
            p.same_candidate_phase,
            p.no_same_channel_intervener,
        ];
        // Unavailable prerequisites are not filled from another field or equal None.
        // Known failed readings remain in predicates(), without a complete assessment.
        if guards.iter().any(Option::is_none) {
            SetupJoinVerdict::Unavailable
        } else if guards.iter().all(|reading| *reading == Some(true)) {
            SetupJoinVerdict::Joinable
        } else {
            SetupJoinVerdict::NotJoinable
        }
    }
}

/// Compare explicit within-phase fragment evidence under approved INT-011.
///
/// Sources: 106-24R1 Chapter 11 section 11.2.7.2 / Figure 11-34 p. 11-50
/// (Format-1 setup fields and n+1), section 11.2.1.1 f p. 11-8 (per-channel
/// sequence and FF->00 rollover), INT-011 owner reconfirmation 2026-11-23.
/// FRMT/RCCVER agreement is literal wire-field equality, not equivalent edition
/// policy. Channel 0 conformance is separate; nonzero channels are not discarded.
///
/// This does not decode or authenticate supplied facts, retain packet provenance,
/// track a stream, maintain independent channel runs, inspect text, apply INT-045
/// closures or authorize a join across them. No raw CSDW/integrity evidence is
/// modified or replaced; the host still owes that evidence and its association.
/// This operation allocates nothing. If its scalar witness is retained, its owner
/// must charge that storage; no ledger admission or full L3 assembler acceptance
/// is implemented here.
pub fn check_setup_join(
    before: SetupJoinFields,
    after: SetupJoinFields,
    context: SetupJoinContext,
) -> SetupJoinCheck {
    SetupJoinCheck {
        before,
        after,
        context,
    }
}
fn equal<T: PartialEq>(left: Option<T>, right: Option<T>) -> Option<bool> {
    left.zip(right).map(|(a, b)| a == b)
}
