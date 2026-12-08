use super::*;
use crate::setup_sequence::mapped::phase::tests::{Stream, frame, in_context, setup, time};
use crate::work_counter::{FreezeAudit, assessment_counts};
use crate::{FramedRegions, ManagedBudget, setup_layout::ExactSetupLayout};
use std::time::{Duration, Instant};

fn root<'c>(c: &'c SetupLayoutContext<'c>, n: usize, b: &mut ManagedBudget) -> Producer<'c> {
    Producer::admit(
        c,
        SessionStart {
            label: Some("assertion, not leading-loss proof"),
        },
        n,
        b,
    )
    .unwrap()
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Evidence {
    roles: u32,
    stop: Option<SetupStreamEvent>,
    unavailable: Option<SetupStreamEvent>,
    join: bool,
    recent: Option<SetupStreamEvent>,
    resolution: Option<Resolution>,
}
fn evidence(o: &Owner) -> Evidence {
    Evidence {
        roles: o.phase.mask,
        stop: o.mapped.state().first_stop(),
        unavailable: o.mapped.state().first_unavailable(),
        join: o.mapped.state().unavailable_join(),
        recent: o.phase.recent.and_then(|r| r.join.first_unavailable()),
        resolution: o.phase.recent.and_then(|r| r.resolution),
    }
}
// Independent lifecycle/evidence oracle: never read the proposed key to decide
// version triggers, and preserve ALL previous payloads for immutable-history checks.
pub(in crate::setup_sequence::mapped::phase::paged) struct Before(
    Vec<(bool, bool, Evidence, Vec<Snapshot>)>,
    Option<usize>,
);
pub(in crate::setup_sequence::mapped::phase::paged) fn before(p: &Producer<'_>) -> Before {
    Before(
        (0..p.owner_count())
            .map(|id| {
                let o = get(&p.owners, id).unwrap();
                (
                    o.phase.seal.is_some() || (p.terminal.is_some() && o.membership.is_none()),
                    o.membership.is_some(),
                    evidence(o),
                    o.assessments.slots[..o.assessments.count]
                        .iter()
                        .map(|s| s.unwrap())
                        .collect(),
                )
            })
            .collect(),
        p.recipient.destination().map(|l| l.owner),
    )
}
pub(in crate::setup_sequence::mapped::phase::paged) fn check(
    p: &Producer<'_>,
    old: Before,
    work: (usize, usize, usize),
    audit: (usize, usize, usize, bool),
) {
    let mut changed = 0;
    let mut visited = 0;
    for id in 0..p.owner_count() {
        let o = get(&p.owners, id).unwrap();
        let (was_frozen, was_active, prev, values) =
            old.0
                .get(id)
                .cloned()
                .unwrap_or((false, false, evidence(o), Vec::new()));
        visited +=
            usize::from(was_active || old.1 == Some(id) || (was_frozen && evidence(o) != prev));
        let frozen = was_frozen || o.phase.seal.is_some() || (was_active && p.terminal.is_some());
        let update = frozen && (!was_frozen || evidence(o) != prev);
        changed += usize::from(update);
        assert_eq!(
            o.assessments.len(),
            values.len() + usize::from(update),
            "owner {id}: exact lifecycle/evidence version trigger"
        );
        for (n, value) in values.iter().enumerate() {
            assert_eq!(
                o.assessments.slots[n],
                Some(*value),
                "historical payload immutable"
            );
            let view = p.assessment(id, Some(n)).unwrap();
            assert_eq!(view.ordinal(), n);
            assert_eq!(
                view.superseded_by(),
                (n + 1 < o.assessments.len()).then_some(n + 1)
            );
        }
        if frozen {
            let view = p.assessment(id, None).unwrap();
            assert_eq!(view.ordinal() + 1, o.assessments.len());
            assert_eq!(view.snapshot().owner, id);
            assert_eq!(view.snapshot().basis, RegistryBasis::NonePending);
            let j = o.mapped.state();
            assert_eq!(view.snapshot().key.roles, o.phase.mask);
            assert_eq!(
                view.snapshot().key.joins,
                u8::from(j.first_stop().is_some())
                    | (u8::from(j.first_unavailable().is_some()) << 1)
                    | (u8::from(j.unavailable_join()) << 2)
            );
            assert_eq!(
                view.snapshot().key.recent,
                o.phase
                    .recent
                    .map_or(0, |r| u8::from(r.join.first_unavailable().is_some())
                        | (u8::from(r.resolution.is_some()) << 1))
            );
            let bytes: Vec<_> = view
                .revision
                .cursor()
                .flat_map(|(_, b)| b.iter().copied())
                .collect();
            assert_eq!(view.snapshot().bytes, byte_oracle(&bytes));
            assert_eq!(view.snapshot().extent, bytes.len());
            if view.snapshot().key.joins & 1 != 0 {
                assert_eq!(view.join_fact(0), o.mapped.state().first_stop());
            }
            if view.snapshot().key.joins & 2 != 0 {
                assert_eq!(view.join_fact(1), o.mapped.state().first_unavailable());
            }
            assert_eq!(
                view.snapshot().field(1, Capability::Cardinality).reason,
                Reason::PendingReviewedRegistry
            );
        } else {
            assert!(matches!(
                p.assessment(id, None),
                Err(Reason::BytesNotFrozen)
            ));
        }
    }
    let now = assessment_counts();
    assert_eq!(
        now.1 - work.1,
        3 * changed,
        "isolated prepare + validate + publish; NO visited/history allowance"
    );
    assert_eq!(now.2 - work.2, changed, "actual writes before FIRST query");
    assert!(
        now.0 - work.0 <= 12 * visited,
        "one fixed relevance check per visited old owner"
    );
    assert!(
        !audit.3,
        "no premature write, even if a guard later restores it"
    );
    if changed > 0 {
        assert_eq!(audit.2, 1);
    }
}
fn packet(s: &mut Stream, p: &mut Producer<'_>, b: &mut ManagedBudget) {
    let old = before(p);
    let work = assessment_counts();
    let audit = FreezeAudit::start();
    s.packet(|raw| {
        p.dispatch(raw, b, &mut Work::default()).unwrap();
    });
    let audit = audit.finish();
    // Inspect written slots before invoking the borrowing assessment port.
    check(p, old, work, audit);
    assert_eq!(b.charged(), super::super::tests::inventory(p));
}
fn unknown(p: &mut Producer<'_>, b: &mut ManagedBudget) {
    let old = before(p);
    let work = assessment_counts();
    let audit = FreezeAudit::start();
    p.observe_unavailable_unknown(super::super::tests::unknown(), b, &mut Work::default())
        .unwrap();
    check(p, old, work, audit.finish());
}
fn terminal(s: &mut Stream, p: &mut Producer<'_>, b: &mut ManagedBudget) {
    let old = before(p);
    let work = assessment_counts();
    let audit = FreezeAudit::start();
    let actual = s
        .reader
        .next_packet_into(&mut s.buf, Instant::now() + Duration::from_secs(10));
    let o = s.ingress.observe(&s.reader, &s.buf, &actual).unwrap();
    p.terminal(&o, b, &mut Work::default()).unwrap();
    check(p, old, work, audit.finish());
    assert_eq!(b.charged(), super::super::tests::inventory(p));
}
// Full contiguous TEST oracle, intentionally independent of Cache::feed.
fn byte_oracle(b: &[u8]) -> StructuralFacts {
    let layout = |x: u8| x <= 0x20 || x == 0x7f;
    let mut facts = StructuralFacts {
        substantive: b.iter().any(|&x| x != b';' && !layout(x)),
        last_non_layout: b
            .iter()
            .enumerate()
            .rev()
            .find(|(_, x)| !layout(**x))
            .map(|(i, &x)| (i, x)),
        first_high: b.iter().position(|&x| x >= 0x80),
        first_nul_field: None,
        first_name_omission: None,
        first_missing_colon: None,
        first_empty_name: None,
    };
    for f in FramedRegions::new(b) {
        if f.semicolon_span().is_none() {
            continue;
        }
        let raw = f.raw_span().get(b).unwrap();
        let body = &raw[..raw.len() - 1];
        if body.iter().all(|&x| layout(x)) {
            continue;
        }
        if f.colon_span().is_none() {
            facts.first_missing_colon.get_or_insert(f.raw_span());
        } else if f
            .code_name_span()
            .unwrap()
            .get(b)
            .unwrap()
            .iter()
            .all(|&x| layout(x))
        {
            facts
                .first_empty_name
                .get_or_insert(f.code_name_span().unwrap());
        }
    }
    // Reuse the existing contiguous character-finding oracle, whose run/boundary
    // algorithm is independent of the incremental cache (INT-036/RFC20).
    for finding in crate::CharacterFindings::new(b) {
        match finding.kind() {
            crate::CharacterFindingKind::InternalNameOmissionInformation => {
                if let Some(span) = finding.locations().next() {
                    facts.first_name_omission.get_or_insert(span);
                }
            }
            crate::CharacterFindingKind::NulFieldInformation => {
                if let Some(span) = finding.locations().next() {
                    facts.first_nul_field.get_or_insert(span.start());
                }
            }
        }
    }
    facts
}
/// Interpretations: INT-034, INT-035, INT-037, INT-048
#[test]
fn structural_truth_table_preserves_layout_malformed_high_bytes_cuts_and_exact_locations_across_all_seams()
 {
    for text in [
        b"".as_slice(),
        b" \0\t\x7f",
        b";;; \0;",
        b"A:b;",
        b"A:b; \n",
        b"BROKEN;",
        b" :x;",
        b"A:\xff;",
        b"\xff",
        b"\xff;",
        b"A:b;\xff",
        b"A:b;TAIL:",
        b"A:b;;BROKEN;Z:",
        b" A \0 B :c\0d;",
        b"A B:c;",
        b" A\0 :c;",
        b"A\0 B:c;",
        b"A \t B:c;",
        b"A\xff\0B:c;",
        b"A\0\xffB:c;",
        b"A\0 B\tC:c;",
        b"\xef\xbb\xbfA:b;",
        b"\xef\xbb\xbfA:b",
        b" \xef\xbb\xbfA:b;",
    ] {
        for split in 0..=text.len() {
            for tail in [false, true] {
                in_context(ExactSetupLayout::V24R1, |c| {
                    let mut wire = [
                        setup(7, 0, 0, &text[..split]),
                        setup(7, 1, 0, &text[split..]),
                    ]
                    .concat();
                    if tail {
                        wire.extend([0; 40]);
                    }
                    let mut s = Stream::new(wire, true);
                    let mut b = ManagedBudget::new(16 << 20);
                    let mut p = root(c, 2, &mut b);
                    packet(&mut s, &mut p, &mut b);
                    packet(&mut s, &mut p, &mut b);
                    assert!(matches!(p.assessment(0, None), Err(Reason::BytesNotFrozen)));
                    b.try_set_limit(b.charged()).unwrap();
                    terminal(&mut s, &mut p, &mut b);
                    let a = p.assessment(0, None).unwrap();
                    let v = a.snapshot();
                    let marker = crate::encoding::leading_marker(text);
                    let last = text.iter().rev().find(|&&x| x > 0x20 && x != 0x7f);
                    let substantive = text.iter().any(|&x| x != b';' && x > 0x20 && x != 0x7f);
                    let expected = if marker.is_some() {
                        Structure::Unavailable(Reason::UnsupportedEncodingMarker)
                    } else if !substantive {
                        Structure::NoSubstantiveAttributes
                    } else if last != Some(&b';') {
                        Structure::Cut
                    } else {
                        Structure::ClosedTerminated
                    };
                    assert_eq!(v.structure, expected, "{text:?} split {split}");
                    assert_eq!(
                        v.aggregate(),
                        Aggregate::Unavailable(Reason::PendingReviewedRegistry)
                    );
                    assert_eq!(
                        v.cut.is_some(),
                        marker.is_none() && substantive && last != Some(&b';')
                    );
                    let report = a.to_string();
                    assert!(report.contains("Registry basis: none/pending"));
                    assert!(report.contains(env!("CARGO_PKG_VERSION")));
                    assert!(
                        report
                            .contains("Record classification: Unavailable; semantic use: blocked")
                    );
                    if matches!(expected, Structure::ClosedTerminated) {
                        assert!(report.contains("closed and semicolon-terminated"));
                    }
                    if v.cut.is_some() {
                        assert!(report.contains("Structural Incomplete; blocking cut at"));
                    }
                    assert!(v.reasons().any(|r| r == Reason::LeadingProofUnavailable));
                    // A non-clean EOF is qualified SOURCE evidence, not an invented TMATS cut.
                    terminal(&mut s, &mut p, &mut b);
                    drop((s.reader, s.buf));
                    assert_eq!(
                        p.assessment(0, None).unwrap().snapshot().bytes,
                        byte_oracle(text)
                    );
                });
            }
        }
    }
}
/// Interpretations: INT-034, INT-048
#[test]
fn structural_gap_and_csdw_at_semicolon_are_ambiguous_without_registry_and_cut_stays_fully_blocking()
 {
    for (sequence, srcc) in [(2, 0), (1, 1)] {
        in_context(ExactSetupLayout::V24R1, |c| {
            let mut s = Stream::new(
                [
                    setup(7, 0, 0, b"A:b;"),
                    if srcc == 1 {
                        frame(
                            7,
                            sequence,
                            1,
                            &[13, 0, 0, 0, b'C', b':', b'd', b';'],
                            false,
                            false,
                        )
                    } else {
                        setup(7, sequence, 0, b"C:d;")
                    },
                    time(9, 0),
                ]
                .concat(),
                true,
            );
            let mut b = ManagedBudget::new(16 << 20);
            let mut p = root(c, 2, &mut b);
            packet(&mut s, &mut p, &mut b);
            packet(&mut s, &mut p, &mut b);
            packet(&mut s, &mut p, &mut b);
            let a = p.assessment(0, None).unwrap();
            assert_eq!(a.snapshot().aggregate(), Aggregate::Ambiguous);
            assert!(a.to_string().contains("Ambiguous — structural split"));
            // Storage/rendering seam: an independently retained cut alongside
            // established ambiguity must keep its FULL blocking force.
            let mut v = *a.snapshot();
            v.structural_split = true;
            v.cut = Some(Span::new(0, 1, v.extent).unwrap());
            struct Render(Snapshot);
            impl fmt::Display for Render {
                fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                    self.0.render(f)
                }
            }
            let rendered = Render(v).to_string();
            assert!(rendered.contains("full blocking force"));
            assert!(rendered.contains("Ambiguous — structural split"));
            assert!(rendered.contains("semantic use: blocked"));
        });
    }
}
fn assert_cut_disagreement(post_seal: bool, csdw_change: bool) {
    in_context(ExactSetupLayout::V24R1, |c| {
        let srcc = u8::from(post_seal);
        let mut wire = Vec::new();
        if post_seal {
            wire.extend(time(9, 0));
        }
        wire.extend(setup(7, 0, srcc, b"A:b"));
        if post_seal {
            wire.extend(time(9, 1));
        }
        wire.extend(if csdw_change {
            frame(
                7,
                1,
                1,
                &[13, 0, 0, 0, b'C', b':', b'd', b';'],
                false,
                false,
            )
        } else {
            setup(7, 2, srcc, b"C:d;")
        });
        if !post_seal {
            wire.extend(time(9, 0));
        }
        let mut s = Stream::new(wire, true);
        let mut b = ManagedBudget::new(16 << 20);
        let mut p = root(c, 2, &mut b);
        let deliveries = if post_seal { 4 } else { 3 };
        for _ in 0..deliveries {
            packet(&mut s, &mut p, &mut b);
        }
        let a = p.assessment(0, None).unwrap();
        assert_eq!(a.snapshot().structure, Structure::Cut);
        assert!(!a.snapshot().structural_split);
        assert_eq!(
            a.snapshot().aggregate(),
            Aggregate::Unavailable(Reason::PendingReviewedRegistry)
        );
        assert_eq!(a.snapshot().cut, Some(Span::new(0, 3, 3).unwrap()));
        let report = a.to_string();
        assert!(report.contains("Structural Incomplete; blocking cut at"));
        assert!(report.contains("full blocking force"));
        assert!(!report.contains("Ambiguous — structural split"));
    });
}
/// Interpretations: INT-034, INT-048. An attribute cut is not a semicolon boundary.
#[test]
fn cut_plus_preseal_gap_is_not_structural_ambiguity() {
    assert_cut_disagreement(false, false);
}
/// Interpretations: INT-034, INT-048. An attribute cut is not a semicolon boundary.
#[test]
fn cut_plus_preseal_rccver_change_is_not_structural_ambiguity() {
    assert_cut_disagreement(false, true);
}
/// Interpretations: INT-034, INT-048. An attribute cut is not a semicolon boundary.
#[test]
fn cut_plus_postseal_gap_is_not_structural_ambiguity() {
    assert_cut_disagreement(true, false);
}
/// Interpretations: INT-034, INT-048. An attribute cut is not a semicolon boundary.
#[test]
fn cut_plus_postseal_rccver_change_is_not_structural_ambiguity() {
    assert_cut_disagreement(true, true);
}
/// Interpretations: INT-034, INT-045, INT-048
#[test]
fn postseal_rccver_change_uses_the_same_first_packet_full_observation() {
    in_context(ExactSetupLayout::V24R1, |c| {
        let mut s = Stream::new(
            [
                time(9, 0),
                setup(7, 0, 1, b"A:b;"),
                time(9, 1),
                frame(
                    7,
                    1,
                    1,
                    &[13, 1, 0, 0, b'C', b':', b'd', b';'],
                    false,
                    false,
                ),
            ]
            .concat(),
            true,
        );
        let mut b = ManagedBudget::new(16 << 20);
        let mut p = root(c, 2, &mut b);
        for _ in 0..3 {
            packet(&mut s, &mut p, &mut b);
        }
        let original = *p.assessment(0, None).unwrap().snapshot();
        assert_eq!(original.structure, Structure::ClosedTerminated);
        assert!(!original.structural_split);
        packet(&mut s, &mut p, &mut b);
        let o = get(&p.owners, 0).unwrap();
        let stop = o.mapped.state().first_stop().unwrap().observation();
        let Some(Resolution::Packet { event, .. }) = o.phase.recent.unwrap().resolution else {
            panic!()
        };
        let resolved = event.observation();
        assert_eq!(stop.origin, resolved.origin);
        assert_eq!(stop.origin.packet_ordinal, Some(3));
        assert_eq!(stop.fields.rccver, None);
        assert_eq!(resolved.fields.rccver, Some(13));
        assert_eq!(stop.fields.sequence, Some(1));
        assert_eq!(resolved.fields.sequence, Some(1));
        let current = p.assessment(0, None).unwrap();
        assert_eq!(current.ordinal(), 1);
        assert_eq!(*p.assessment(0, Some(0)).unwrap().snapshot(), original);
        assert_eq!(current.snapshot().structure, Structure::ClosedTerminated);
        assert!(current.snapshot().structural_split);
        assert_eq!(current.snapshot().aggregate(), Aggregate::Ambiguous);
        assert!(current.to_string().contains("Ambiguous — structural split"));
    });
}
fn assert_format_only_change(post_seal: bool) {
    in_context(ExactSetupLayout::V24R1, |c| {
        let srcc = u8::from(post_seal);
        let mut wire = Vec::new();
        if post_seal {
            wire.extend(time(9, 0));
        }
        wire.extend(setup(7, 0, srcc, b"A:b;"));
        if post_seal {
            wire.extend(time(9, 1));
        }
        // V24R1: toggle only the format bit to XML; RCCVER stays 14,
        // SRCC stays unchanged, and the channel sequence is exactly +1.
        wire.extend(frame(
            7,
            1,
            1,
            &[14, 2 | srcc, 0, 0, b'C', b':', b'd', b';'],
            false,
            false,
        ));
        if !post_seal {
            wire.extend(time(9, 0));
        }
        let mut s = Stream::new(wire, true);
        let mut b = ManagedBudget::new(16 << 20);
        let mut p = root(c, 2, &mut b);
        let original = if post_seal {
            for _ in 0..3 {
                packet(&mut s, &mut p, &mut b);
            }
            let v = *p.assessment(0, None).unwrap().snapshot();
            assert!(!v.structural_split);
            Some(v)
        } else {
            packet(&mut s, &mut p, &mut b);
            None
        };
        packet(&mut s, &mut p, &mut b);
        if !post_seal {
            packet(&mut s, &mut p, &mut b);
        }
        let o = get(&p.owners, 0).unwrap();
        let before = o.mapped.state().last().unwrap();
        let first = o.mapped.state().first_stop().unwrap().observation();
        let after = if post_seal {
            let Some(Resolution::Packet { event, .. }) = o.phase.recent.unwrap().resolution else {
                panic!()
            };
            let full = event.observation();
            assert_eq!(first.origin, full.origin);
            assert_eq!(first.fields.format, None);
            full
        } else {
            first
        };
        assert_eq!(before.fields.format, Some(false));
        assert_eq!(after.fields.format, Some(true));
        assert_eq!(before.fields.rccver, Some(14));
        assert_eq!(after.fields.rccver, Some(14));
        assert_eq!(before.fields.sequence, Some(0));
        assert_eq!(after.fields.sequence, Some(1));
        let a = p.assessment(0, None).unwrap();
        assert_eq!(a.ordinal(), usize::from(post_seal));
        assert_eq!(a.snapshot().structure, Structure::ClosedTerminated);
        assert_eq!(a.snapshot().cut, None);
        assert!(a.snapshot().structural_split);
        assert_eq!(a.snapshot().aggregate(), Aggregate::Ambiguous);
        assert!(a.to_string().contains("Ambiguous — structural split"));
        if let Some(original) = original {
            let previous = p.assessment(0, Some(0)).unwrap();
            assert_eq!(*previous.snapshot(), original);
            assert_eq!(previous.superseded_by(), Some(1));
        }
    });
}
/// Interpretations: INT-034, INT-048
#[test]
fn preseal_format_only_change_at_semicolon_is_structurally_ambiguous() {
    assert_format_only_change(false);
}
/// Interpretations: INT-034, INT-045, INT-048
#[test]
fn postseal_format_only_change_at_semicolon_is_structurally_ambiguous() {
    assert_format_only_change(true);
}
#[test]
fn unavailable_reasons_have_exact_distinct_renderings_and_pending_is_per_item_and_capability() {
    let rows = [
        (
            Reason::PendingReviewedRegistry,
            "Unavailable — pending reviewed registry",
        ),
        (Reason::BytesNotFrozen, "Unavailable — bytes not frozen"),
        (Reason::XmlFormat, "Unknown — XML completeness not assessed"),
        (
            Reason::UnsupportedFormat,
            "Unavailable — unsupported setup format",
        ),
        (
            Reason::FormatUnavailable,
            "Unavailable — setup format unavailable",
        ),
        (
            Reason::UnsupportedEncodingMarker,
            "Unavailable — unsupported leading encoding marker",
        ),
        (
            Reason::LeadingProofUnavailable,
            "Unavailable — leading-loss proof unavailable",
        ),
        (
            Reason::RequiredSourceUnavailable,
            "Unavailable — required source bytes or bounds unavailable",
        ),
        (
            Reason::ShaPrerequisitesUnavailable,
            "Unavailable — sealed-domain SHA prerequisites unavailable",
        ),
        (
            Reason::QiPrerequisitesUnavailable,
            "Unavailable — byte-identity exception prerequisites unavailable",
        ),
        (
            Reason::GoverningPrerequisitesUnavailable,
            "Unavailable — governing target or adoption proof unavailable",
        ),
    ];
    for (r, text) in rows {
        assert_eq!(r.to_string(), text);
    }
    let caps = [
        Capability::Definition,
        Capability::Identity,
        Capability::Cardinality,
        Capability::RequiredPresence,
        Capability::Value,
        Capability::Edition,
        Capability::LinkedScope,
        Capability::SemanticCounters,
        Capability::UsableOperands,
    ];
    in_context(ExactSetupLayout::V24R1, |c| {
        let mut s = Stream::new(setup(7, 0, 0, b"G\\SHA:guess;X-unknown:;X-unknown:;"), true);
        let mut b = ManagedBudget::new(16 << 20);
        let mut p = root(c, 1, &mut b);
        packet(&mut s, &mut p, &mut b);
        terminal(&mut s, &mut p, &mut b);
        let a = p.assessment(0, None).unwrap();
        for why in [
            Reason::PendingReviewedRegistry,
            Reason::LeadingProofUnavailable,
            Reason::ShaPrerequisitesUnavailable,
            Reason::QiPrerequisitesUnavailable,
            Reason::GoverningPrerequisitesUnavailable,
        ] {
            assert!(a.snapshot().reasons().any(|r| r == why));
            assert!(a.to_string().contains(&why.to_string()));
        }
        use Prerequisite::*;
        assert_eq!(
            a.snapshot().missing().collect::<Vec<_>>(),
            vec![
                Missing {
                    owner: 0,
                    reason: Reason::LeadingProofUnavailable,
                    prerequisites: &[LeadingLossProof]
                },
                Missing {
                    owner: 0,
                    reason: Reason::ShaPrerequisitesUnavailable,
                    prerequisites: &[ReviewedDefinition, RequiredAlgorithm, SealedDomain]
                },
                Missing {
                    owner: 0,
                    reason: Reason::QiPrerequisitesUnavailable,
                    prerequisites: &[QiRule, ByteIdentity]
                },
                Missing {
                    owner: 0,
                    reason: Reason::GoverningPrerequisitesUnavailable,
                    prerequisites: &[GoverningTarget, AdoptionProof]
                },
            ]
        );
        for item in 0..3 {
            for capability in caps {
                assert_eq!(
                    a.snapshot().field(item, capability),
                    PendingDefinition {
                        item,
                        capability,
                        reason: Reason::PendingReviewedRegistry,
                        basis: RegistryBasis::NonePending
                    }
                );
            }
        }
        assert_eq!(a.snapshot().structure, Structure::ClosedTerminated);
        assert_eq!(
            a.snapshot().aggregate(),
            Aggregate::Unavailable(Reason::PendingReviewedRegistry)
        );
        assert_eq!(
            p.assessment(99, None).err(),
            Some(Reason::RequiredSourceUnavailable)
        );
    });
}
/// Interpretations: INT-045, INT-046, INT-048
#[test]
fn immutable_versions_follow_first_roles_uncertainty_resolution_not_summaries_and_keep_negative_first_resolution()
 {
    for seq in [1, 2] {
        in_context(ExactSetupLayout::V24R1, |c| {
            let mut s = Stream::new(
                [
                    time(9, 0),
                    setup(7, 0, 1, b"A:b;"),
                    time(9, 1),
                    frame(8, 0, 2, &[], false, false),
                    setup(7, seq, 1, b"C:d;"),
                    setup(7, seq + 1, 1, b"E:f;"),
                ]
                .concat(),
                true,
            );
            let mut b = ManagedBudget::new(16 << 20);
            let mut p = root(c, 3, &mut b);
            for _ in 0..3 {
                packet(&mut s, &mut p, &mut b);
            }
            assert_eq!(get(&p.owners, 0).unwrap().assessments.len(), 1);
            packet(&mut s, &mut p, &mut b);
            assert_eq!(get(&p.owners, 0).unwrap().assessments.len(), 1);
            unknown(&mut p, &mut b);
            let uncertain = get(&p.owners, 0).unwrap().assessments.len();
            assert_eq!(uncertain, 2);
            unknown(&mut p, &mut b);
            assert_eq!(get(&p.owners, 0).unwrap().assessments.len(), uncertain);
            packet(&mut s, &mut p, &mut b);
            assert!(p.assessment(0, Some(0)).unwrap().uncertainty().is_none());
            assert!(p.assessment(0, Some(1)).unwrap().uncertainty().is_some());
            assert!(p.assessment(0, Some(1)).unwrap().resolution().is_none());
            assert!(p.assessment(0, None).unwrap().resolution().is_some());
            let resolved = get(&p.owners, 0).unwrap().assessments.len();
            assert_eq!(resolved, 3);
            assert_eq!(
                p.assessment(0, None)
                    .unwrap()
                    .snapshot()
                    .possible_premature_seal,
                seq == 1
            );
            assert_eq!(
                p.assessment(0, None).unwrap().snapshot().aggregate(),
                if seq == 2 {
                    Aggregate::Ambiguous
                } else {
                    Aggregate::Unavailable(Reason::PendingReviewedRegistry)
                }
            );
            assert!(
                !p.assessment(0, Some(0))
                    .unwrap()
                    .snapshot()
                    .structural_split
            );
            let prior = *p.assessment(0, None).unwrap().snapshot();
            packet(&mut s, &mut p, &mut b);
            assert_eq!(*p.assessment(0, None).unwrap().snapshot(), prior);
            assert_eq!(p.assessment(0, Some(0)).unwrap().superseded_by(), Some(1));
            terminal(&mut s, &mut p, &mut b);
            let p = p;
            let a = p.assessment(0, Some(0)).unwrap();
            let last = p.assessment(0, None).unwrap();
            assert!(a.same_revision(&last));
            let mut bb = ManagedBudget::new(16 << 20);
            let mut other = root(c, 1, &mut bb);
            let mut ss = Stream::new(setup(7, 0, 0, b"A:b;"), true);
            // A different producer with equal source bytes is not this revision.
            packet(&mut ss, &mut other, &mut bb);
            terminal(&mut ss, &mut other, &mut bb);
            assert!(!a.same_revision(&other.assessment(0, None).unwrap()));
        });
    }
}
#[test]
fn all_38_physical_slots_and_corrupt_counts_refuse_before_write_without_eviction() {
    in_context(ExactSetupLayout::V24R1, |c| {
        let mut s = Stream::new(setup(7, 0, 0, b""), true);
        let mut b = ManagedBudget::new(16 << 20);
        let mut p = root(c, 1, &mut b);
        packet(&mut s, &mut p, &mut b);
        terminal(&mut s, &mut p, &mut b);
        let o = get_mut(&mut p.owners, 0).unwrap();
        let value = o.assessments.slots[0].unwrap();
        assert_eq!(o.assessments.slots.len(), 38);
        assert_eq!(CAPACITY, 38);
        assert_eq!(o.assessments.capacity(), 38);
        assert!(size_of::<History>() >= 38 * size_of::<Option<Snapshot>>() + size_of::<usize>());
        // Storage-only seam, NOT a claim a real trace emits 38 versions.
        for i in 1..38 {
            assert_eq!(o.assessments.next().unwrap(), i);
            let a = Prepared {
                receiver: std::ptr::from_ref(&o.assessments).addr(),
                count: i,
                before: Some(value),
                after: value,
            };
            a.publish(o);
        }
        let saved = format!("{:?}", o.assessments);
        assert!(o.assessments.next().is_err());
        assert_eq!(saved, format!("{:?}", o.assessments));
        o.assessments.count = 1;
        assert!(o.assessments.current().unwrap().is_some());
        assert!(
            o.assessments.next().is_err(),
            "occupied prospective slot cannot be overwritten"
        );
        o.assessments.count = usize::MAX;
        assert!(o.assessments.current().is_err());
        assert!(o.assessments.next().is_err());
        o.assessments.count = 2;
        o.assessments.slots[1] = None;
        assert!(o.assessments.current().is_err());
    });
}

/// Interpretations: INT-034, INT-048
#[test]
fn xml_and_unavailable_format_keep_physical_facts_cuts_and_distinct_reasons() {
    in_context(ExactSetupLayout::V24R1, |c| {
        // 106-24R1 Ch11 Fig11-34 pp11-50–51: FRMT bit9, SRCC bit8.
        let mut s = Stream::new(
            frame(7, 0, 1, &[14, 2, 0, 0, b'X', b':', b'v'], false, false),
            true,
        );
        let mut b = ManagedBudget::new(16 << 20);
        let mut p = root(c, 1, &mut b);
        packet(&mut s, &mut p, &mut b);
        terminal(&mut s, &mut p, &mut b);
        let a = p.assessment(0, None).unwrap();
        assert_eq!(
            a.snapshot().structure,
            Structure::Unavailable(Reason::XmlFormat)
        );
        assert_eq!(a.snapshot().cut, None);
        assert!(a.raw_suffix().is_some());
        assert!(!a.to_string().contains("blocking cut"));
        assert!(
            a.to_string()
                .contains("Unknown — XML completeness not assessed")
        );
        let o = get(&p.owners, 0).unwrap();
        let mut plan = Plan::new(&o.phase);
        plan.first = None;
        let v = build(0, *o.mapped.frozen().unwrap(), &plan, o.mapped.state());
        assert_eq!(
            v.structure,
            Structure::Unavailable(Reason::FormatUnavailable)
        );
        assert_eq!(v.cut, None);
        assert!(v.bytes.last_non_layout.is_some());
    });
    // No-FRMT historical binding is NOT guessed to mean reviewed ASCII.
    in_context(ExactSetupLayout::V07, |c| {
        let mut s = Stream::new(setup(7, 0, 0, b"A:b;"), true);
        let mut b = ManagedBudget::new(16 << 20);
        let mut p = root(c, 1, &mut b);
        packet(&mut s, &mut p, &mut b);
        terminal(&mut s, &mut p, &mut b);
        assert_eq!(
            p.assessment(0, None).unwrap().snapshot().structure,
            Structure::Unavailable(Reason::UnsupportedFormat)
        );
    });
}

#[test]
fn last_target_snapshot_tampering_and_unwind_preserve_same_pending_until_one_commit() {
    use crate::producer_delivery::{DeliveryError, DeliveryScope};
    use std::io::Cursor;
    for terminal_boundary in [false, true] {
        for mode in [1, 2, 3, 4, 5, 7, 8] {
            in_context(ExactSetupLayout::V24R1, |c| {
                let wire = if terminal_boundary {
                    [setup(7, 0, 0, b"A:b;"), setup(7, 2, 0, b"")].concat()
                } else {
                    [
                        time(9, 0),
                        setup(7, 0, 1, b"A:b;"),
                        setup(8, 0, 1, b""),
                        time(9, 1),
                    ]
                    .concat()
                };
                let mut s = Stream::new(wire, true);
                let mut b = ManagedBudget::new(16 << 20);
                let mut p = root(c, 2, &mut b);
                let scope_bytes =
                    DeliveryScope::<Cursor<Vec<u8>>, Producer<'_>>::control_bytes().unwrap();
                let mut scope =
                    DeliveryScope::admit(&mut s.reader, &mut s.buf, &mut p, (None, None), &mut b)
                        .unwrap();
                for _ in 0..if terminal_boundary { 2 } else { 3 } {
                    let a = scope.read_access().unwrap();
                    let actual = a
                        .reader
                        .next_packet_into(a.packet, Instant::now() + Duration::from_secs(10));
                    scope
                        .project(&actual)
                        .unwrap()
                        .try_dispatch(&mut b, &mut Work::default())
                        .unwrap();
                }
                b.try_set_limit(b.charged()).unwrap();
                let a = scope.read_access().unwrap();
                let actual = a
                    .reader
                    .next_packet_into(a.packet, Instant::now() + Duration::from_secs(10));
                let mut pending = scope.project(&actual).unwrap();
                let ordinal = pending.bank().next_ordinal;
                let actual_ptr = std::ptr::from_ref(pending.actual());
                let saved = super::super::tests::snapshot(pending.bank(), &b);
                for _ in 0..2 {
                    let _fault = super::fault::arm(mode, 1);
                    let count = assessment_counts();
                    let audit = FreezeAudit::start();
                    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        if terminal_boundary {
                            pending.try_terminal(&mut b, &mut Work::default())
                        } else {
                            pending
                                .try_dispatch(&mut b, &mut Work::default())
                                .map(|_| ())
                        }
                    }));
                    if mode == 7 {
                        assert!(result.is_err());
                    } else {
                        assert!(matches!(
                            result.unwrap(),
                            Err(DeliveryError::Phase(PhaseError::Inconsistent))
                        ));
                    }
                    let (_, writes, commits, bad) = audit.finish();
                    assert_eq!((writes, commits, bad), (0, 0, false));
                    assert_eq!(assessment_counts().2, count.2);
                    assert_eq!(saved, super::super::tests::snapshot(pending.bank(), &b));
                    assert_eq!(pending.bank().next_ordinal, ordinal);
                    assert_eq!(std::ptr::from_ref(pending.actual()), actual_ptr);
                    assert_eq!(
                        super::super::tests::inventory(pending.bank()) + scope_bytes,
                        b.charged()
                    );
                    b.try_set_limit(b.charged() + 1).unwrap();
                    b.try_set_limit(b.charged()).unwrap();
                }
                if terminal_boundary {
                    pending.try_terminal(&mut b, &mut Work::default()).unwrap();
                } else {
                    pending.try_dispatch(&mut b, &mut Work::default()).unwrap();
                }
                assert_eq!(get(&pending.bank().owners, 0).unwrap().assessments.len(), 1);
                assert_eq!(get(&pending.bank().owners, 1).unwrap().assessments.len(), 1);
                assert!(matches!(
                    pending.try_terminal(&mut b, &mut Work::default()),
                    Err(DeliveryError::AlreadyAccepted)
                ));
            });
        }
    }
}

#[test]
fn each_new_postfreeze_role_bit_independently_requires_a_snapshot() {
    in_context(ExactSetupLayout::V24R1, |c| {
        let mut s = Stream::new(setup(7, 0, 0, b"A:b;"), true);
        let mut b = ManagedBudget::new(16 << 20);
        let mut p = root(c, 1, &mut b);
        packet(&mut s, &mut p, &mut b);
        terminal(&mut s, &mut p, &mut b);
        let o = get(&p.owners, 0).unwrap();
        for bit in 0..32 {
            if o.phase.mask & (1 << bit) != 0 {
                continue;
            }
            // Reducer-input seam isolates this trigger from concurrent join/Q
            // changes. Real role31+resolution is exercised on real bytes above.
            let mut plan = Plan::new(&o.phase);
            plan.new_roles = 1 << bit;
            let a = Prepared::prepare(o, 0, &plan, None)
                .unwrap()
                .expect("new role requires a version");
            assert_eq!(a.after.key.roles, o.phase.mask | (1 << bit));
            a.validate(o, 0, &plan, None).unwrap();
            assert_eq!(a.after.key.joins, a.before.unwrap().key.joins);
            assert_eq!(a.after.key.recent, a.before.unwrap().key.recent);
        }
    });
}

#[test]
fn initial_and_late_snapshot_work_is_constant_across_long_text_receipt_and_snapshot_histories() {
    for (n, text) in [
        (4, b"x".as_slice()),
        (4000, b"x".as_slice()),
        (4000, b"".as_slice()),
        (1, vec![b'x'; 400_000].as_slice()),
    ] {
        in_context(ExactSetupLayout::V24R1, |c| {
            let mut wire = time(9, 0);
            for i in 0..n {
                wire.extend(setup(7, i as u8, 1, text));
            }
            wire.extend(time(9, 1));
            wire.extend(setup(7, n as u8, 1, b"A:b;"));
            let mut s = Stream::new(wire, true);
            let mut b = ManagedBudget::new(64 << 20);
            let mut p = root(c, 1, &mut b);
            for _ in 0..=n {
                packet(&mut s, &mut p, &mut b);
                if p.owner_count() > 0 {
                    assert_eq!(get(&p.owners, 0).unwrap().assessments.len(), 0);
                }
            }
            let old = assessment_counts();
            packet(&mut s, &mut p, &mut b);
            let after = assessment_counts();
            assert_eq!(after.1 - old.1, 3);
            assert_eq!(after.2 - old.2, 1);
            let old = assessment_counts();
            unknown(&mut p, &mut b);
            assert_eq!(assessment_counts().1 - old.1, 3);
            let old = assessment_counts();
            unknown(&mut p, &mut b);
            assert_eq!(assessment_counts().1 - old.1, 0);
            packet(&mut s, &mut p, &mut b);
            let history = get(&p.owners, 0).unwrap().assessments.len();
            let old = assessment_counts();
            for _ in 0..100 {
                unknown(&mut p, &mut b);
            }
            assert_eq!(assessment_counts().1 - old.1, 0);
            assert_eq!(get(&p.owners, 0).unwrap().assessments.len(), history);
        });
    }
}

#[test]
fn snapshot_controls_and_full_owner_cost_are_pinned_on_native_and_i686() {
    let sizes = (
        size_of::<History>(),
        size_of::<Snapshot>(),
        size_of::<Prepared>(),
        size_of::<Assessment<'_, '_>>(),
        query_controls(),
        size_of::<Owner>(),
    );
    #[cfg(target_pointer_width = "64")]
    assert_eq!(sizes, (7608, 200, 416, 40, 272, 38176));
    #[cfg(target_pointer_width = "32")]
    assert_eq!(sizes, (3956, 104, 216, 20, 140, 25516));
    println!(
        "structural {}-bit history/snapshot/prepared/borrow/query/Owner {sizes:?}",
        usize::BITS
    );
}

#[test]
fn continuous_links_on_empty_cut_or_xml_bytes_do_not_become_otherwise_complete_premature_seals() {
    for (text, xml) in [
        (b"".as_slice(), false),
        (b"A:b".as_slice(), false),
        (b"A:b;".as_slice(), true),
    ] {
        in_context(ExactSetupLayout::V24R1, |c| {
            let packet_bytes = |seq| {
                if xml {
                    let mut body = vec![14, 3, 0, 0];
                    body.extend(text);
                    frame(7, seq, 1, &body, false, false)
                } else {
                    setup(7, seq, 1, text)
                }
            };
            let mut s = Stream::new(
                [time(9, 0), packet_bytes(0), time(9, 1), packet_bytes(1)].concat(),
                true,
            );
            let mut b = ManagedBudget::new(16 << 20);
            let mut p = root(c, 1, &mut b);
            for _ in 0..4 {
                packet(&mut s, &mut p, &mut b);
            }
            assert!(
                get(&p.owners, 0)
                    .unwrap()
                    .phase
                    .has(Role::FirstContinuousFollower)
            );
            assert!(
                !p.assessment(0, None)
                    .unwrap()
                    .snapshot()
                    .possible_premature_seal
            );
            assert_eq!(
                p.assessment(0, None).unwrap().snapshot().aggregate(),
                Aggregate::Unavailable(Reason::PendingReviewedRegistry)
            );
        });
    }
}

#[test]
fn unavailable_join_barrier_is_a_separate_version_input_even_with_first_uncertainty() {
    in_context(ExactSetupLayout::V24R1, |c| {
        let mut s = Stream::new(
            [time(9, 0), setup(7, 0, 1, b"A:b;"), time(9, 1)].concat(),
            true,
        );
        let mut b = ManagedBudget::new(16 << 20);
        let mut p = root(c, 1, &mut b);
        for _ in 0..3 {
            packet(&mut s, &mut p, &mut b);
        }
        unknown(&mut p, &mut b);
        let o = get(&p.owners, 0).unwrap();
        let mut obs = o.mapped.state().last().unwrap();
        obs.fields.sequence = None;
        // Reducer-only withheld-operand seam; a public packet cannot forge this
        // observation (final receiver validation still checks actual bytes).
        let preview = o.mapped.state().preview_fragment(
            obs,
            SetupJoinScope {
                same_reviewed_binding: Some(true),
                same_candidate_phase: Some(true),
            },
        );
        let mut plan = Plan::new(&o.phase);
        plan.join = Some(o.mapped.no_text(preview).unwrap());
        let a = Prepared::prepare(o, 0, &plan, None).unwrap().unwrap();
        assert_eq!(a.after.key.joins & 6, 6);
        assert_eq!(a.before.unwrap().key.joins & 6, 2);
        assert_eq!(a.after.key.recent, a.before.unwrap().key.recent);
        assert_eq!(a.after.key.roles, a.before.unwrap().key.roles);
        assert_eq!(a.count, 2);
        a.validate(o, 0, &plan, None).unwrap();
    });
}

// Deliberately poisonous stand-in for any attempt to activate an inactive or
// guessed definition. There is no production registry port to supply it to.
// Mutation probes replace the typed pending result with this call and MUST fail.
#[allow(dead_code)]
pub(super) fn inactive_registry_poison() -> ! {
    panic!("unreviewed registry data consulted")
}

#[test]
fn equal_foreign_histories_and_same_count_changed_current_payload_refuse_final_validation() {
    in_context(ExactSetupLayout::V24R1, |c| {
        let mut ba = ManagedBudget::new(16 << 20);
        let mut bb = ManagedBudget::new(16 << 20);
        let mut a = root(c, 1, &mut ba);
        let mut b = root(c, 1, &mut bb);
        let mut sa = Stream::new(setup(7, 0, 0, b"A:b;"), true);
        let mut sb = Stream::new(setup(7, 0, 0, b"A:b;"), true);
        packet(&mut sa, &mut a, &mut ba);
        terminal(&mut sa, &mut a, &mut ba);
        packet(&mut sb, &mut b, &mut bb);
        terminal(&mut sb, &mut b, &mut bb);
        let o = get(&a.owners, 0).unwrap();
        let mut p = Plan::new(&o.phase);
        p.new_roles = Role::RecoveryBeforePacket.bit();
        let ready = Prepared::prepare(o, 0, &p, None).unwrap().unwrap();
        assert!(
            ready
                .validate(get(&b.owners, 0).unwrap(), 0, &p, None)
                .is_err()
        );
        ready.validate(o, 0, &p, None).unwrap();
        let o = get_mut(&mut a.owners, 0).unwrap();
        let saved = o.assessments.slots[0];
        o.assessments.slots[0].as_mut().unwrap().bytes.first_high = Some(99);
        let modified = format!("{:?}", o.assessments);
        assert!(ready.validate(o, 0, &p, None).is_err());
        assert_eq!(modified, format!("{:?}", o.assessments));
        o.assessments.slots[0] = saved;
        ready.validate(o, 0, &p, None).unwrap();
    });
}

#[test]
fn equal_empty_revisions_on_reused_slots_stay_distinct_and_moving_does_not_rebase_history() {
    in_context(ExactSetupLayout::V24R1, |c| {
        let mut s = Stream::new(
            [
                time(9, 0),
                setup(7, 0, 1, b""),
                time(9, 1),
                setup(7, 1, 1, b""),
                time(9, 2),
            ]
            .concat(),
            true,
        );
        let mut b = ManagedBudget::new(16 << 20);
        let mut p = root(c, 1, &mut b);
        packet(&mut s, &mut p, &mut b);
        packet(&mut s, &mut p, &mut b);
        let old = p.active_coordinate(0).unwrap();
        packet(&mut s, &mut p, &mut b);
        packet(&mut s, &mut p, &mut b);
        assert!(!p.current_coordinate(old));
        packet(&mut s, &mut p, &mut b);
        let p = std::convert::identity(p);
        let first = p.assessment(0, None).unwrap();
        let second = p.assessment(1, None).unwrap();
        assert!(!first.same_revision(&second));
        assert_eq!(first.snapshot().owner, 0);
        assert_eq!(second.snapshot().owner, 1);
        assert_eq!(first.snapshot().bytes, second.snapshot().bytes);
        let before = assessment_counts();
        for _ in 0..100 {
            assert_eq!(p.assessment(0, None).unwrap().ordinal(), first.ordinal());
        }
        assert_eq!(
            assessment_counts(),
            before,
            "queries do not lazily publish/catch up versions"
        );
    });
}

/// Interpretations: INT-034, INT-051
#[test]
fn integrity_failure_does_not_fabricate_a_cut_or_clear_pending_registry() {
    for (data_bad, secondary_bad) in [(true, false), (false, true)] {
        in_context(ExactSetupLayout::V24R1, |c| {
            let mut s = Stream::new(
                frame(
                    7,
                    0,
                    1,
                    &[14, 0, 0, 0, b'A', b':', b'b', b';'],
                    data_bad,
                    secondary_bad,
                ),
                true,
            );
            let mut b = ManagedBudget::new(16 << 20);
            let mut p = root(c, 1, &mut b);
            packet(&mut s, &mut p, &mut b);
            terminal(&mut s, &mut p, &mut b);
            let a = p.assessment(0, None).unwrap();
            assert_eq!(a.snapshot().cut, None);
            assert_eq!(a.snapshot().structure, Structure::ClosedTerminated);
            assert_eq!(
                a.snapshot().aggregate(),
                Aggregate::Unavailable(Reason::PendingReviewedRegistry)
            );
        });
    }
}

#[test]
fn negative_or_unavailable_first_resolution_is_retained_without_searching_for_later_success() {
    for unavailable in [false, true] {
        in_context(ExactSetupLayout::V24R1, |c| {
            let first = if unavailable {
                setup(7, 1, 1, b"X:y;")
            } else {
                frame(7, 2, 2, &[], false, false)
            };
            let mut s = Stream::new(
                [
                    time(9, 0),
                    setup(7, 0, 1, b"A:b;"),
                    time(9, 1),
                    first,
                    setup(7, 1, 1, b"C:d;"),
                ]
                .concat(),
                true,
            );
            let mut b = ManagedBudget::new(16 << 20);
            let mut p = root(c, 3, &mut b);
            for _ in 0..3 {
                packet(&mut s, &mut p, &mut b);
            }
            if unavailable {
                // Same cfg(test) unproved-context seam as #267: actual source
                // remains real/readable; no public binding override is added.
                get_mut(&mut p.owners, 0)
                    .unwrap()
                    .phase
                    .recent
                    .as_mut()
                    .unwrap()
                    .context ^= 1;
            }
            packet(&mut s, &mut p, &mut b);
            let original = p.assessment(0, None).unwrap().resolution().unwrap();
            match original {
                Resolution::Packet { event, .. } => assert_eq!(
                    event.kind(),
                    if unavailable {
                        SetupStreamEventKind::Unavailable
                    } else {
                        SetupStreamEventKind::NotJoinable
                    }
                ),
                _ => panic!("actual packet resolution expected"),
            }
            assert!(
                !p.assessment(0, None)
                    .unwrap()
                    .snapshot()
                    .possible_premature_seal
            );
            assert!(p.continuity_packet_info(0).is_some());
            let snap = *p.assessment(0, None).unwrap().snapshot();
            if !unavailable {
                assert_eq!(
                    p.recipient.destination().unwrap().owner,
                    0,
                    "ordinary negative did not hand off S"
                );
                packet(&mut s, &mut p, &mut b);
                assert_eq!(p.assessment(0, None).unwrap().resolution(), Some(original));
                assert_eq!(*p.assessment(0, None).unwrap().snapshot(), snap);
                assert!(
                    !get(&p.owners, 0)
                        .unwrap()
                        .phase
                        .has(Role::FirstContinuousFollower)
                );
            }
        });
    }
}

#[test]
fn append_and_activation_validate_changed_frozen_targets_on_the_same_pending_before_commit() {
    use crate::producer_delivery::{DeliveryError, DeliveryScope};
    use std::io::Cursor;
    for append in [false, true] {
        for mode in [1, 2, 4, 5, 7, 8] {
            in_context(ExactSetupLayout::V24R1, |c| {
                let wire = if append {
                    [
                        time(9, 0),
                        setup(7, 0, 1, b"A:b;"),
                        setup(7, 2, 0, b"C:d;"),
                        time(9, 1),
                        setup(7, 3, 0, b"E:f;"),
                    ]
                    .concat()
                } else {
                    [
                        time(9, 0),
                        setup(7, 0, 1, b"A:b;"),
                        time(9, 1),
                        setup(7, 1, 1, b"C:d;"),
                    ]
                    .concat()
                };
                let warm = if append { 4 } else { 3 };
                let mut s = Stream::new(wire, true);
                let mut b = ManagedBudget::new(16 << 20);
                let mut p = root(c, 2, &mut b);
                let scope_bytes =
                    DeliveryScope::<Cursor<Vec<u8>>, Producer<'_>>::control_bytes().unwrap();
                let mut scope =
                    DeliveryScope::admit(&mut s.reader, &mut s.buf, &mut p, (None, None), &mut b)
                        .unwrap();
                for _ in 0..warm {
                    let a = scope.read_access().unwrap();
                    let actual = a
                        .reader
                        .next_packet_into(a.packet, Instant::now() + Duration::from_secs(10));
                    scope
                        .project(&actual)
                        .unwrap()
                        .try_dispatch(&mut b, &mut Work::default())
                        .unwrap();
                }
                assert_eq!(get(&scope.bank().owners, 0).unwrap().assessments.len(), 1);
                assert_eq!(scope.bank().active_count(), usize::from(append));
                let a = scope.read_access().unwrap();
                let actual = a
                    .reader
                    .next_packet_into(a.packet, Instant::now() + Duration::from_secs(10));
                let mut pending = scope.project(&actual).unwrap();
                let ordinal = pending.bank().next_ordinal;
                let info = pending.packet().info().map(std::ptr::from_ref);
                let actual_ptr = std::ptr::from_ref(pending.actual());
                let saved = super::super::tests::snapshot(pending.bank(), &b);
                let limit = b.limit();
                for _ in 0..2 {
                    let _fault = super::fault::arm(mode, 0);
                    let count = assessment_counts();
                    let audit = FreezeAudit::start();
                    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        pending.try_dispatch(&mut b, &mut Work::default())
                    }));
                    if mode == 7 {
                        assert!(result.is_err());
                    } else {
                        assert!(matches!(
                            result.unwrap(),
                            Err(DeliveryError::Phase(PhaseError::Inconsistent))
                        ));
                    }
                    let (_, writes, commits, bad) = audit.finish();
                    assert_eq!((writes, commits, bad), (0, 0, false));
                    assert_eq!(assessment_counts().2, count.2);
                    assert_eq!(saved, super::super::tests::snapshot(pending.bank(), &b));
                    assert_eq!(pending.packet().info().map(std::ptr::from_ref), info);
                    assert_eq!(std::ptr::from_ref(pending.actual()), actual_ptr);
                    assert_eq!(pending.bank().next_ordinal, ordinal);
                    assert!(pending.events().is_none());
                    assert_eq!(
                        super::super::tests::inventory(pending.bank()) + scope_bytes,
                        b.charged()
                    );
                    b.try_set_limit(b.charged()).unwrap();
                    b.try_set_limit(limit).unwrap();
                }
                let counts = assessment_counts();
                pending.try_dispatch(&mut b, &mut Work::default()).unwrap();
                assert_eq!(assessment_counts().1 - counts.1, 3);
                assert_eq!(assessment_counts().2 - counts.2, 1);
                assert_eq!(pending.bank().owner_count(), 2);
                assert_eq!(pending.bank().next_ordinal, ordinal + 1);
                assert_eq!(get(&pending.bank().owners, 0).unwrap().assessments.len(), 2);
                let final_state = super::super::tests::snapshot(pending.bank(), &b);
                assert!(matches!(
                    pending.try_dispatch(&mut b, &mut Work::default()),
                    Err(DeliveryError::AlreadyAccepted)
                ));
                assert_eq!(
                    final_state,
                    super::super::tests::snapshot(pending.bank(), &b)
                );
            });
        }
    }
}

/// Interpretations: INT-034, INT-048
#[test]
fn readable_ordinary_stop_sequence_proves_a_gap_without_a_setup_join_check_and_is_not_skipped() {
    for (first, ordinary, gap) in [(0, 1, false), (0, 2, true), (255, 0, false), (255, 1, true)] {
        in_context(ExactSetupLayout::V24R1, |c| {
            let mut s = Stream::new(
                [
                    time(9, 0),
                    setup(7, first, 1, b"A:b;"),
                    frame(7, ordinary, 2, &[], false, false),
                    time(9, 1),
                    setup(7, first.wrapping_add(3), 1, b"C:d;"),
                ]
                .concat(),
                true,
            );
            let mut b = ManagedBudget::new(16 << 20);
            let mut p = root(c, 1, &mut b);
            for _ in 0..4 {
                packet(&mut s, &mut p, &mut b);
            }
            let expected = if gap {
                Aggregate::Ambiguous
            } else {
                Aggregate::Unavailable(Reason::PendingReviewedRegistry)
            };
            let a = p.assessment(0, None).unwrap();
            assert_eq!(a.snapshot().aggregate(), expected);
            let stop = a.join_fact(0).unwrap();
            assert_eq!(stop.kind(), SetupStreamEventKind::Interrupted);
            assert!(stop.check().is_none());
            assert_eq!(stop.observation().origin.packet_ordinal, Some(2));
            packet(&mut s, &mut p, &mut b);
            assert_eq!(
                p.assessment(0, None).unwrap().snapshot().aggregate(),
                expected,
                "do not skip the first actual ordinary stop to reinterpret a later packet as this boundary"
            );
        });
    }
}
