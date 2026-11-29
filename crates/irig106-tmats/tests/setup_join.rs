use irig106_tmats::{
    SetupJoinCheck, SetupJoinContext, SetupJoinFields, SetupJoinPredicates, SetupJoinVerdict,
    check_setup_join,
};

fn fields(sequence: u8) -> SetupJoinFields {
    SetupJoinFields {
        channel: Some(0),
        data_type: Some(0x01),
        sequence: Some(sequence),
        format: Some(false),
        rccver: Some(0x0e),
    }
}
fn context() -> SetupJoinContext {
    SetupJoinContext {
        same_reviewed_binding: Some(true),
        same_candidate_phase: Some(true),
        no_same_channel_intervener: Some(true),
    }
}

#[test]
fn every_sequence_pair_uses_the_literal_modulo_256_successor_table() {
    // Independent literal oracle: no wrapping arithmetic from the implementation.
    const NEXT: [u8; 256] = [
        1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25,
        26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48,
        49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71,
        72, 73, 74, 75, 76, 77, 78, 79, 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94,
        95, 96, 97, 98, 99, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113,
        114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 130, 131,
        132, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143, 144, 145, 146, 147, 148, 149,
        150, 151, 152, 153, 154, 155, 156, 157, 158, 159, 160, 161, 162, 163, 164, 165, 166, 167,
        168, 169, 170, 171, 172, 173, 174, 175, 176, 177, 178, 179, 180, 181, 182, 183, 184, 185,
        186, 187, 188, 189, 190, 191, 192, 193, 194, 195, 196, 197, 198, 199, 200, 201, 202, 203,
        204, 205, 206, 207, 208, 209, 210, 211, 212, 213, 214, 215, 216, 217, 218, 219, 220, 221,
        222, 223, 224, 225, 226, 227, 228, 229, 230, 231, 232, 233, 234, 235, 236, 237, 238, 239,
        240, 241, 242, 243, 244, 245, 246, 247, 248, 249, 250, 251, 252, 253, 254, 255, 0,
    ];
    for first in 0..=u8::MAX {
        for second in 0..=u8::MAX {
            let check = check_setup_join(fields(first), fields(second), context());
            let expected = if second == NEXT[usize::from(first)] {
                SetupJoinVerdict::Joinable
            } else {
                SetupJoinVerdict::NotJoinable
            };
            assert_eq!(check.verdict(), expected, "{first} -> {second}");
            assert_eq!(check.before(), fields(first));
            assert_eq!(check.after(), fields(second));
            assert_eq!(check.context(), context());
        }
    }
}

#[test]
fn type_profile_phase_and_known_interruption_are_independent_guards() {
    let before = fields(255);
    let after = fields(0);
    for code in 0..=u8::MAX {
        for change_before in [true, false] {
            let mut left = before;
            let mut right = after;
            if change_before {
                left.data_type = Some(code);
            } else {
                right.data_type = Some(code);
            }
            let check = check_setup_join(left, right, context());
            assert_eq!(
                check.verdict(),
                if code == 0x01 {
                    SetupJoinVerdict::Joinable
                } else {
                    SetupJoinVerdict::NotJoinable
                }
            );
        }
    }
    for (left, right, expected) in [
        (false, false, SetupJoinVerdict::Joinable),
        (true, true, SetupJoinVerdict::Joinable),
        (false, true, SetupJoinVerdict::NotJoinable),
        (true, false, SetupJoinVerdict::NotJoinable),
    ] {
        assert_eq!(
            check_setup_join(
                SetupJoinFields {
                    format: Some(left),
                    ..before
                },
                SetupJoinFields {
                    format: Some(right),
                    ..after
                },
                context()
            )
            .verdict(),
            expected
        );
    }
    for (left, right, expected) in [
        (0x0d, 0x0d, SetupJoinVerdict::Joinable),
        (0x0e, 0x0e, SetupJoinVerdict::Joinable),
        (0x0d, 0x0e, SetupJoinVerdict::NotJoinable),
        (0x0e, 0x0d, SetupJoinVerdict::NotJoinable),
    ] {
        assert_eq!(
            check_setup_join(
                SetupJoinFields {
                    rccver: Some(left),
                    ..before
                },
                SetupJoinFields {
                    rccver: Some(right),
                    ..after
                },
                context()
            )
            .verdict(),
            expected
        );
    }
    for changed in [
        SetupJoinContext {
            same_reviewed_binding: Some(false),
            ..context()
        },
        SetupJoinContext {
            same_candidate_phase: Some(false),
            ..context()
        },
        SetupJoinContext {
            no_same_channel_intervener: Some(false),
            ..context()
        },
    ] {
        let check = check_setup_join(before, after, changed);
        assert_eq!(check.verdict(), SetupJoinVerdict::NotJoinable);
        assert_eq!(check.context(), changed);
    }
    // A known interruption is still decisive after a full wrap happens to
    // restore +1; a low counter is not proof that the stream was uninterrupted.
    assert_eq!(
        check_setup_join(
            fields(10),
            fields(11),
            SetupJoinContext {
                no_same_channel_intervener: Some(false),
                ..context()
            }
        )
        .verdict(),
        SetupJoinVerdict::NotJoinable
    );
}

#[test]
fn missing_evidence_is_unavailable_and_never_equal_to_another_missing_value() {
    for missing_before in [true, false] {
        for index in 0..5 {
            let mut before = fields(0);
            let mut after = fields(1);
            let selected = if missing_before {
                &mut before
            } else {
                &mut after
            };
            match index {
                0 => selected.channel = None,
                1 => selected.data_type = None,
                2 => selected.sequence = None,
                3 => selected.format = None,
                4 => selected.rccver = None,
                _ => unreachable!(),
            }
            let check = check_setup_join(before, after, context());
            assert_eq!(check.verdict(), SetupJoinVerdict::Unavailable);
            assert_eq!(check.before(), before);
            assert_eq!(check.after(), after);
            match index {
                0 => {
                    before.channel = None;
                    after.channel = None;
                }
                1 => {
                    before.data_type = None;
                    after.data_type = None;
                }
                2 => {
                    before.sequence = None;
                    after.sequence = None;
                }
                3 => {
                    before.format = None;
                    after.format = None;
                }
                4 => {
                    before.rccver = None;
                    after.rccver = None;
                }
                _ => unreachable!(),
            }
            assert_eq!(
                check_setup_join(before, after, context()).verdict(),
                SetupJoinVerdict::Unavailable
            );
        }
    }
    for missing in [
        SetupJoinContext {
            same_reviewed_binding: None,
            ..context()
        },
        SetupJoinContext {
            same_candidate_phase: None,
            ..context()
        },
        SetupJoinContext {
            no_same_channel_intervener: None,
            ..context()
        },
    ] {
        assert_eq!(
            check_setup_join(fields(0), fields(1), missing).verdict(),
            SetupJoinVerdict::Unavailable
        );
    }
}

#[test]
fn other_channels_are_neither_a_join_nor_a_stop_for_the_open_channel() {
    for channel in [1, 42, 0xffff] {
        let incoming = SetupJoinFields {
            channel: Some(channel),
            data_type: Some(0xff),
            sequence: None,
            format: None,
            rccver: None,
        };
        let check = check_setup_join(
            fields(255),
            incoming,
            SetupJoinContext {
                same_reviewed_binding: None,
                same_candidate_phase: None,
                no_same_channel_intervener: None,
            },
        );
        assert_eq!(check.verdict(), SetupJoinVerdict::OtherChannel);
        assert_eq!(check.after(), incoming);
        assert_eq!(check.predicates().same_channel, Some(false));
    }
    // Nonzero setup channels can join; channel 0 conformance is a separate rule.
    for channel in [0, 1, 42, 0xffff] {
        assert_eq!(
            check_setup_join(
                SetupJoinFields {
                    channel: Some(channel),
                    ..fields(255)
                },
                SetupJoinFields {
                    channel: Some(channel),
                    ..fields(0)
                },
                context()
            )
            .verdict(),
            SetupJoinVerdict::Joinable
        );
    }
}

#[test]
fn all_readings_and_supplied_scalar_witnesses_survive_a_failed_assessment() {
    let before = SetupJoinFields {
        channel: Some(7),
        data_type: Some(0),
        sequence: Some(4),
        format: Some(false),
        rccver: Some(0x0d),
    };
    let after = SetupJoinFields {
        channel: Some(7),
        data_type: Some(1),
        sequence: Some(9),
        format: Some(true),
        rccver: Some(0x0e),
    };
    let supplied_context = SetupJoinContext {
        same_reviewed_binding: Some(false),
        same_candidate_phase: None,
        no_same_channel_intervener: Some(false),
    };
    let check = check_setup_join(before, after, supplied_context);
    assert_eq!(
        check.predicates(),
        SetupJoinPredicates {
            same_channel: Some(true),
            both_format1: Some(false),
            sequence_successor: Some(false),
            format_agreement: Some(false),
            rccver_agreement: Some(false),
            same_reviewed_binding: Some(false),
            same_candidate_phase: None,
            no_same_channel_intervener: Some(false),
        }
    );
    assert_eq!(check.verdict(), SetupJoinVerdict::NotJoinable);
    assert_eq!(check.before(), before);
    assert_eq!(check.after(), after);
    assert_eq!(check.context(), supplied_context);
    assert!(format!("{check:?}").len() < 1600);
    fn assert_copy_send_sync<T: Copy + Send + Sync>() {}
    assert_copy_send_sync::<SetupJoinCheck>();
    assert_eq!(
        check_setup_join(fields(0), fields(1), context()).predicates(),
        SetupJoinPredicates {
            same_channel: Some(true),
            both_format1: Some(true),
            sequence_successor: Some(true),
            format_agreement: Some(true),
            rccver_agreement: Some(true),
            same_reviewed_binding: Some(true),
            same_candidate_phase: Some(true),
            no_same_channel_intervener: Some(true),
        }
    );
}

#[test]
fn each_known_failed_guard_decides_against_joining_with_another_guard_unknown() {
    for failed in 0..7 {
        for missing in 0..7 {
            if failed == missing {
                continue;
            }
            let before = fields(0);
            let mut after = fields(1);
            let mut supplied = context();
            match failed {
                0 => after.data_type = Some(0),
                1 => after.sequence = Some(7),
                2 => after.format = Some(true),
                3 => after.rccver = Some(0x0d),
                4 => supplied.same_reviewed_binding = Some(false),
                5 => supplied.same_candidate_phase = Some(false),
                6 => supplied.no_same_channel_intervener = Some(false),
                _ => unreachable!(),
            }
            match missing {
                0 => after.data_type = None,
                1 => after.sequence = None,
                2 => after.format = None,
                3 => after.rccver = None,
                4 => supplied.same_reviewed_binding = None,
                5 => supplied.same_candidate_phase = None,
                6 => supplied.no_same_channel_intervener = None,
                _ => unreachable!(),
            }
            let check = check_setup_join(before, after, supplied);
            assert_eq!(check.verdict(), SetupJoinVerdict::NotJoinable);
            let p = check.predicates();
            assert_eq!(p.same_channel, Some(true));
            let readings = [
                p.both_format1,
                p.sequence_successor,
                p.format_agreement,
                p.rccver_agreement,
                p.same_reviewed_binding,
                p.same_candidate_phase,
                p.no_same_channel_intervener,
            ];
            assert_eq!(readings[failed], Some(false));
            assert_eq!(readings[missing], None);
            assert_eq!(readings.iter().filter(|r| **r == Some(false)).count(), 1);
            assert_eq!(readings.iter().filter(|r| r.is_none()).count(), 1);
            assert_eq!(check.before(), before);
            assert_eq!(check.after(), after);
            assert_eq!(check.context(), supplied);
        }
    }
}
