use irig106_tmats::{
    AmbiguityAcceptanceLabel, DiagnosticPresenceStatus as D, Group, NamePartPattern, NamePattern,
    PresenceAccess, PresenceRecordEvidence, PresenceTextBoundary as B,
    QualifiedPresenceStatus as S, RecordAmbiguity as A, RecordCompleteness as C, TmatsDocument,
};
fn evidence(completeness: C, ambiguity: A, retained_cut: bool) -> PresenceRecordEvidence {
    PresenceRecordEvidence {
        completeness,
        ambiguity,
        retained_cut,
    }
}

/// Interpretations: INT-031, INT-034, INT-042, INT-048
#[test]
fn record_gate_truth_table_applies_before_both_presence_and_absence() {
    let parts = [NamePartPattern::new(b"ID", 0).unwrap()];
    let p = NamePattern::new(Group::T, true, &parts).unwrap();
    let key_doc = TmatsDocument::copy_source(b"T-1\\ID:q;").unwrap();
    let key = key_doc
        .raw_items()
        .next()
        .unwrap()
        .match_name(&p)
        .unwrap()
        .unwrap();
    let label = AmbiguityAcceptanceLabel::new("caller accepts this split").unwrap();
    // Expected eligibility is assigned literally by row, independent of the gate.
    let rows = [
        (C::Complete, A::NonAmbiguous, false, true, true),
        (C::Complete, A::Ambiguous, false, false, true),
        (C::Complete, A::Unavailable, false, false, false),
        (C::Incomplete, A::NonAmbiguous, false, false, false),
        (C::Incomplete, A::Ambiguous, false, false, false),
        (C::Incomplete, A::Unavailable, false, false, false),
        (C::Unavailable, A::NonAmbiguous, false, false, false),
        (C::Unavailable, A::Ambiguous, false, false, false),
        (C::Unavailable, A::Unavailable, false, false, false),
        (C::Complete, A::NonAmbiguous, true, false, false),
        (C::Complete, A::Ambiguous, true, false, false),
        (C::Complete, A::Unavailable, true, false, false),
        (C::Incomplete, A::NonAmbiguous, true, false, false),
        (C::Incomplete, A::Ambiguous, true, false, false),
        (C::Incomplete, A::Unavailable, true, false, false),
        (C::Unavailable, A::NonAmbiguous, true, false, false),
        (C::Unavailable, A::Ambiguous, true, false, false),
        (C::Unavailable, A::Unavailable, true, false, false),
    ];
    for (source, raw, known) in [
        (&b"T-1\\ID:;"[..], D::Present, Some(true)),
        (&b"T-2\\ID:;"[..], D::Absent, Some(false)),
        (&b"T-1\\I\xffD:;"[..], D::CannotEvaluate, None),
        (&b"BROKEN;"[..], D::AnalysisRequired, None),
    ] {
        let doc = TmatsDocument::copy_source(source).unwrap();
        let query = doc.diagnostic_presence(p, &key).unwrap();
        for (complete, ambiguous, cut, strict, opt) in rows {
            let record = evidence(complete, ambiguous, cut);
            for (policy, allowed) in [
                (PresenceAccess::Strict, strict),
                (PresenceAccess::AcceptAmbiguity(label), opt),
            ] {
                let result = query.qualified_summary(record, policy).unwrap();
                assert_eq!(result.diagnostic_summary().status(), raw);
                assert_eq!(result.record_evidence(), record);
                assert_eq!(result.text_boundary(), B::Terminated);
                let expected = if allowed { known } else { None };
                assert_eq!(
                    result.known_is_specified(),
                    expected,
                    "{record:?} {policy:?} {raw:?}"
                );
                assert_eq!(result.known_is_not_specified(), expected.map(|b| !b));
                assert_eq!(
                    result.status(),
                    match expected {
                        Some(true) => S::Present,
                        Some(false) => S::Absent,
                        None => S::CannotEvaluate,
                    }
                );
                assert_eq!(
                    result.accepted_ambiguity_label(),
                    if opt && !strict && allowed {
                        Some(label.as_str())
                    } else {
                        None
                    }
                );
            }
        }
        assert_eq!(doc.source_bytes(), source);
    }
}

/// Interpretations: INT-031, INT-034, INT-035, INT-042, INT-048
#[test]
fn cut_empty_padding_and_empty_regions_cannot_be_promoted_even_by_opt_in() {
    let parts = [NamePartPattern::new(b"ID", 0).unwrap()];
    let p = NamePattern::new(Group::T, true, &parts).unwrap();
    let kd = TmatsDocument::copy_source(b"T-1\\ID:q;").unwrap();
    let key = kd
        .raw_items()
        .next()
        .unwrap()
        .match_name(&p)
        .unwrap()
        .unwrap();
    let label = AmbiguityAcceptanceLabel::new("ambiguous split accepted").unwrap();
    let fixtures: &[(&[u8], B, D)] = &[
        (b"T-2\\ID:v;R-1\\", B::Unterminated, D::Absent),
        (b"T-1\\ID:v;R-1\\", B::Unterminated, D::Present),
        (b"T-2\\ID:v;R-1\\ \r\n\0\x1a", B::Unterminated, D::Absent),
        (b"", B::NoSubstantiveAttributes, D::Absent),
        (b" \r\n\0\x1a\x7f", B::NoSubstantiveAttributes, D::Absent),
        (b";; \r\n;\0;", B::NoSubstantiveAttributes, D::Absent),
    ];
    for &(source, boundary, diagnostic) in fixtures {
        let doc = TmatsDocument::copy_source(source).unwrap();
        let query = doc.diagnostic_presence(p, &key).unwrap();
        for (record, policy) in [
            (
                evidence(C::Incomplete, A::NonAmbiguous, false),
                PresenceAccess::Strict,
            ),
            (
                evidence(C::Complete, A::NonAmbiguous, false),
                PresenceAccess::Strict,
            ),
            (
                evidence(C::Complete, A::Ambiguous, false),
                PresenceAccess::AcceptAmbiguity(label),
            ),
        ] {
            let r = query.qualified_summary(record, policy).unwrap();
            assert_eq!(r.diagnostic_summary().status(), diagnostic);
            assert_eq!(r.text_boundary(), boundary);
            assert_eq!(r.status(), S::CannotEvaluate);
            assert_eq!(r.known_is_specified(), None);
            assert_eq!(r.known_is_not_specified(), None);
            assert_eq!(r.accepted_ambiguity_label(), None);
        }
    }
}

/// Interpretations: INT-031, INT-034, INT-048
#[test]
fn opt_in_is_labelled_per_query_and_never_cures_retained_leading_loss() {
    assert!(AmbiguityAcceptanceLabel::new("").is_none());
    assert!(AmbiguityAcceptanceLabel::new(" \t\n").is_none());
    let parts = [NamePartPattern::new(b"ID", 0).unwrap()];
    let p = NamePattern::new(Group::T, true, &parts).unwrap();
    let doc = TmatsDocument::copy_source(b"T-2\\ID:;").unwrap();
    let kd = TmatsDocument::copy_source(b"T-1\\ID:q;").unwrap();
    let key = kd
        .raw_items()
        .next()
        .unwrap()
        .match_name(&p)
        .unwrap()
        .unwrap();
    let query = doc.diagnostic_presence(p, &key).unwrap();
    let label_text = String::from("reviewed split assumption, query 7");
    let label = AmbiguityAcceptanceLabel::new(&label_text).unwrap();
    let record = evidence(C::Complete, A::Ambiguous, false);
    let accepted = query
        .qualified_summary(record, PresenceAccess::AcceptAmbiguity(label))
        .unwrap();
    assert_eq!(accepted.known_is_specified(), Some(false));
    assert_eq!(
        accepted.accepted_ambiguity_label(),
        Some(label_text.as_str())
    );
    assert_eq!(
        accepted.accepted_ambiguity_label().unwrap().as_ptr(),
        label_text.as_ptr()
    );
    let blocked = query
        .qualified_summary(record, PresenceAccess::Strict)
        .unwrap();
    assert_eq!(blocked.status(), S::CannotEvaluate);
    assert_eq!(blocked.accepted_ambiguity_label(), None);
    let cut = query
        .qualified_summary(
            evidence(C::Complete, A::Ambiguous, true),
            PresenceAccess::AcceptAmbiguity(label),
        )
        .unwrap();
    assert_eq!(cut.text_boundary(), B::Terminated);
    assert_eq!(cut.status(), S::CannotEvaluate);
    assert!(cut.record_evidence().retained_cut);
    assert_eq!(cut.access_policy(), PresenceAccess::AcceptAmbiguity(label));
}

/// Interpretations: INT-034, INT-035, INT-036, INT-042
#[test]
fn literal_boundary_table_keeps_high_bytes_and_all_actual_layout_bytes_distinct() {
    // Independent Q25/INT-035 layout oracle; ';' deliberately absent.
    const LAYOUT: &[u8] = b"\x00\x01\x02\x03\x04\x05\x06\x07\x08\x09\x0a\x0b\x0c\x0d\x0e\x0f\x10\x11\x12\x13\x14\x15\x16\x17\x18\x19\x1a\x1b\x1c\x1d\x1e\x1f\x20\x7f";
    let parts = [NamePartPattern::new(b"ID", 0).unwrap()];
    let p = NamePattern::new(Group::T, true, &parts).unwrap();
    let kd = TmatsDocument::copy_source(b"T-1\\ID:q;").unwrap();
    let key = kd
        .raw_items()
        .next()
        .unwrap()
        .match_name(&p)
        .unwrap()
        .unwrap();
    let record = evidence(C::Complete, A::NonAmbiguous, false);
    for byte in 0..=u8::MAX {
        let mut source = b"T-2\\ID:v;".to_vec();
        source.push(byte);
        let doc = TmatsDocument::copy_source(&source).unwrap();
        let r = doc
            .diagnostic_presence(p, &key)
            .unwrap()
            .qualified_summary(record, PresenceAccess::Strict)
            .unwrap();
        let terminated = LAYOUT.contains(&byte) || byte == b';';
        assert_eq!(
            r.text_boundary(),
            if terminated {
                B::Terminated
            } else {
                B::Unterminated
            },
            "byte={byte}"
        );
        assert_eq!(
            r.known_is_specified(),
            if terminated { Some(false) } else { None },
            "byte={byte}"
        );
        assert_eq!(doc.source_bytes(), source);
    }
    // Invalid/unknown/present-empty attributes still count as substantive;
    // this negative boundary check is not a field validity filter.
    for source in [
        &b":;"[..],
        b"T-2\\ID:;",
        b"T-2\\ID:\xff;",
        b"vendor:garbage;",
    ] {
        let doc = TmatsDocument::copy_source(source).unwrap();
        let r = doc
            .diagnostic_presence(p, &key)
            .unwrap()
            .qualified_summary(record, PresenceAccess::Strict)
            .unwrap();
        assert_eq!(r.text_boundary(), B::Terminated);
        assert_eq!(r.known_is_specified(), Some(false));
    }
}

#[test]
fn qualified_view_preserves_diagnostics_source_and_budget_with_bounded_debug() {
    use irig106_tmats::{ManagedBudget, QualifiedPresence};
    fn send_sync<T: Send + Sync>() {}
    send_sync::<QualifiedPresence<'_>>();
    let parts = [NamePartPattern::new(b"ID", 0).unwrap()];
    let p = NamePattern::new(Group::T, true, &parts).unwrap();
    let mut budget = ManagedBudget::new(1 << 20);
    let doc = TmatsDocument::admit_source(b"T-1\\ID:;T-1\\I\xffD:bad;", &mut budget).unwrap();
    let key = doc
        .raw_items()
        .next()
        .unwrap()
        .admit_name_match(&p, &mut budget)
        .unwrap()
        .unwrap();
    let source_pointer = doc.source_bytes().as_ptr();
    let key_pointer = key.raw_index_spellings().next().unwrap().as_ptr();
    let before = budget.charged();
    let query = doc.diagnostic_presence(p, &key).unwrap();
    let diagnostic = query.summary().unwrap();
    let record = evidence(C::Complete, A::NonAmbiguous, false);
    let r = query
        .qualified_summary(record, PresenceAccess::Strict)
        .unwrap();
    assert_eq!(r.diagnostic_summary(), diagnostic);
    assert_eq!(r.known_is_specified(), Some(true));
    assert_eq!(r.access_policy(), PresenceAccess::Strict);
    assert_eq!(
        format!("{r:?}"),
        "QualifiedPresence { status: Present, record: PresenceRecordEvidence { completeness: Complete, ambiguity: NonAmbiguous, retained_cut: false }, text_boundary: Terminated, ambiguity_opt_in: false }"
    );
    let label_text = "SECRET".repeat(1 << 16);
    let label = AmbiguityAcceptanceLabel::new(&label_text).unwrap();
    assert_eq!(format!("{label:?}"), "AmbiguityAcceptanceLabel { .. }");
    let accepted = query
        .qualified_summary(
            evidence(C::Complete, A::Ambiguous, false),
            PresenceAccess::AcceptAmbiguity(label),
        )
        .unwrap();
    assert_eq!(
        format!("{accepted:?}"),
        "QualifiedPresence { status: Present, record: PresenceRecordEvidence { completeness: Complete, ambiguity: Ambiguous, retained_cut: false }, text_boundary: Terminated, ambiguity_opt_in: true }"
    );
    assert!(format!("{:#?}", accepted).len() < 512);
    assert_eq!(budget.charged(), before);
    assert_eq!(doc.source_bytes().as_ptr(), source_pointer);
    assert_eq!(
        key.raw_index_spellings().next().unwrap().as_ptr(),
        key_pointer
    );
    assert_eq!(query.items().count(), 2);
    let mut replay = Vec::new();
    doc.write_to(&mut replay).unwrap();
    assert_eq!(replay, b"T-1\\ID:;T-1\\I\xffD:bad;");
}

/// Interpretations: INT-034, INT-035, INT-037, INT-042
#[test]
fn high_byte_only_body_is_substantive_even_when_semantic_status_cannot_decide() {
    // INT-034/Q25: no high byte belongs to boundary layout. A terminated high-
    // byte body is substantive, though this never proves record completeness.
    // T-x\ID: 106-24R1 Ch9 Table 9-3 p.9-18 (AN1 condition).
    let parts = [NamePartPattern::new(b"ID", 0).unwrap()];
    let p = NamePattern::new(Group::T, true, &parts).unwrap();
    let kd = TmatsDocument::copy_source(b"T-1\\ID:q;").unwrap();
    let key = kd
        .raw_items()
        .next()
        .unwrap()
        .match_name(&p)
        .unwrap()
        .unwrap();
    for byte in 0x80..=u8::MAX {
        for (suffix, boundary) in [
            (&b";"[..], B::Terminated),
            (&b";\r\n\0\x7f"[..], B::Terminated),
            (&b"\r\n"[..], B::Unterminated),
        ] {
            let mut source = vec![byte];
            source.extend_from_slice(suffix);
            let doc = TmatsDocument::copy_source(&source).unwrap();
            let query = doc.diagnostic_presence(p, &key).unwrap();
            let result = query
                .qualified_summary(
                    evidence(C::Complete, A::NonAmbiguous, false),
                    PresenceAccess::Strict,
                )
                .unwrap();
            assert_eq!(
                result.text_boundary(),
                boundary,
                "byte={byte}, suffix={suffix:?}"
            );
            assert_eq!(result.diagnostic_summary().status(), D::AnalysisRequired);
            assert_eq!(result.status(), S::CannotEvaluate);
            assert_eq!(result.known_is_specified(), None);
            assert_eq!(result.known_is_not_specified(), None);
            assert_eq!(doc.source_bytes(), source);
            let mut replay = Vec::new();
            doc.write_to(&mut replay).unwrap();
            assert_eq!(replay, source);
        }
    }
}
