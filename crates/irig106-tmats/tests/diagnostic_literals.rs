//! Diagnostic literal kernel only; no scope assignment, key repair or presence result.
use irig106_tmats::{
    DiagnosticLiteralCompatibility as C, DiagnosticLiteralEnd as End, DiagnosticLiteralError as E,
    diagnostic_literal_compatibility as compare,
};

/// Interpretations: INT-042
#[test]
fn owner_literal_cases_keep_readable_order_and_allow_only_evidenced_gaps() {
    let cases: &[(&[u8], &[u8], End, C)] = &[
        (b"I\xff", b"ID", End::Complete, C::Compatible),
        (b"I\xff\xfeD", b"ID", End::Complete, C::Compatible),
        (b"ID\xff", b"ID", End::Complete, C::Compatible),
        (b"D\xffI", b"ID", End::Complete, C::Incompatible),
        (b"I", b"ID", End::Complete, C::Incompatible),
        (b"ID2", b"ID", End::Complete, C::Incompatible),
        (b"I", b"ID", End::EofSuffix, C::Compatible),
        (b"", b"ID", End::EofSuffix, C::Compatible),
        (b"", b"ID", End::Complete, C::Incompatible),
        (b"id", b"ID", End::Complete, C::Compatible),
        (b"ID", b"id", End::Complete, C::Compatible),
        (b"I D", b"ID", End::Complete, C::Incompatible),
        (b"I\\D", b"ID", End::Complete, C::Incompatible),
        (b"\xffI\x80D\xff", b"XXIYYDZZ", End::Complete, C::Compatible),
        (b"\xffID", b"IID", End::Complete, C::Compatible),
        (b"I\xffI", b"IDID", End::EofSuffix, C::Compatible),
    ];
    for &(observed, target, end, expected) in cases {
        assert_eq!(
            compare(observed, target, end),
            Ok(expected),
            "{observed:?} {target:?} {end:?}"
        );
    }
}

fn oracle(observed: &[u8], target: &[u8], eof: bool) -> bool {
    // Independent reachability grid: each high byte is a zero-or-more edge;
    // adjacent wildcard edges are equivalent to one maximal run.
    let mut grid = vec![vec![false; target.len() + 1]; observed.len() + 1];
    grid[0][0] = true;
    for i in 0..=observed.len() {
        for j in 0..=target.len() {
            if !grid[i][j] {
                continue;
            }
            if i == observed.len() {
                if eof || j == target.len() {
                    return true;
                }
                continue;
            }
            if observed[i] >= 0x80 {
                grid[i + 1][j] = true;
                if j < target.len() {
                    grid[i][j + 1] = true;
                }
            } else if j < target.len() {
                // Test alphabet: manual class map, not production case folding.
                let left = match observed[i] {
                    b'i' => b'I',
                    b'd' => b'D',
                    byte => byte,
                };
                let right = match target[j] {
                    b'i' => b'I',
                    b'd' => b'D',
                    byte => byte,
                };
                if left == right {
                    grid[i + 1][j + 1] = true;
                }
            }
        }
    }
    false
}

/// Interpretations: INT-042
#[test]
fn exhaustive_small_inputs_match_independent_reachability_oracle() {
    let alphabet = [b'I', b'i', b'D', b' ', 0x80, 0xff];
    for len in 0..=4u32 {
        for encoded in 0..alphabet.len().pow(len) {
            let mut n = encoded;
            let mut observed = vec![0; len as usize];
            for byte in &mut observed {
                *byte = alphabet[n % alphabet.len()];
                n /= alphabet.len();
            }
            for target in [
                b"I".as_slice(),
                b"D",
                b"ID",
                b"DI",
                b"IID",
                b"IDI",
                b"DID",
                b"IDID",
            ] {
                for end in [End::Complete, End::EofSuffix] {
                    let expected = if oracle(&observed, target, end == End::EofSuffix) {
                        C::Compatible
                    } else {
                        C::Incompatible
                    };
                    let original = observed.clone();
                    assert_eq!(
                        compare(&observed, target, end),
                        Ok(expected),
                        "{observed:?} {target:?} {end:?}"
                    );
                    assert_eq!(observed, original);
                }
            }
        }
    }
}

#[test]
fn invalid_target_and_unprojected_control_are_request_refusals() {
    let controls=b"\x00\x01\x02\x03\x04\x05\x06\x07\x08\x09\x0a\x0b\x0c\x0d\x0e\x0f\x10\x11\x12\x13\x14\x15\x16\x17\x18\x19\x1a\x1b\x1c\x1d\x1e\x1f\x7f";
    for end in [End::Complete, End::EofSuffix] {
        for observed in [b"ID".as_slice(), b""] {
            assert_eq!(compare(observed, b"", end), Err(E::EmptyLiteral));
            for target in [b"I D".as_slice(), b"I*", b"I\\D", b"I\xff", b"I\t"] {
                assert_eq!(
                    compare(observed, target, end),
                    Err(E::InvalidLiteralByte { offset: 1 }),
                    "{observed:?} {target:?} {end:?}"
                );
            }
        }
        for &byte in controls {
            let observed = [b'I', byte, b'D'];
            assert_eq!(
                compare(&observed, b"ID", end),
                Err(E::UnprojectedControl { offset: 1 }),
                "control {byte} {end:?}"
            );
            assert_eq!(observed, [b'I', byte, b'D']);
        }
    }
}

/// Interpretations: INT-042
#[test]
fn long_runs_and_repeated_readable_stretches_do_not_assume_run_width() {
    for byte in 0x80..=0xff {
        assert_eq!(
            compare(&[b'I', byte], b"ID", End::Complete),
            Ok(C::Compatible)
        );
    }
    let mut observed = Vec::new();
    for _ in 0..256 {
        observed.extend_from_slice(b"I\x80\xff");
    }
    observed.push(b'D');
    let mut target = vec![b'I'; 256];
    target.push(b'D');
    assert_eq!(
        compare(&observed, &target, End::Complete),
        Ok(C::Compatible)
    );
    *target.last_mut().unwrap() = b'X';
    assert_eq!(
        compare(&observed, &target, End::Complete),
        Ok(C::Incompatible)
    );
}
