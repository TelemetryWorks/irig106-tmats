//! Located diagnostic component matching only; no inferred alignment or presence.
use irig106_tmats::{
    DiagnosticLiteralCompatibility as C, DiagnosticLiteralEnd as End, DiagnosticLiteralError as L,
    DiagnosticNameMatchError as E, Span, TmatsDocument,
};

/// Interpretations: INT-036, INT-042
#[test]
fn literal_components_omit_controls_without_retrimming_internal_spaces() {
    let cases: &[(&[u8], usize, &[u8], C)] = &[
        (b"COMMENT:x;T-1\\I\r\xffD:v;", 4, b"ID", C::Compatible),
        (b"COMMENT:x;T-1\\ I\xffD:v;", 4, b"ID", C::Incompatible),
        (
            b"COMMENT:x;D-1\\I\xffD \\NEXT:v;",
            4,
            b"ID",
            C::Incompatible,
        ),
        (b"COMMENT:x;T-1\\I\xffD :v;", 4, b"ID", C::Compatible),
        (b"COMMENT:x;T-1\\I\xff\r\xfeD:v;", 5, b"ID", C::Compatible),
        (b"COMMENT:x;T-1\\D\xffI:v;", 3, b"ID", C::Incompatible),
        (b"COMMENT:x;T-1\\\xffID:v;", 3, b"IID", C::Compatible),
        (b"COMMENT:x;T-1\\I D:v;", 3, b"ID", C::Incompatible),
        (b"COMMENT:x;T-1\\i\xffD:v;", 3, b"id", C::Compatible),
    ];
    for &(source, len, target, expected) in cases {
        let document = TmatsDocument::copy_source(source).unwrap();
        let item = document.raw_items().nth(1).unwrap();
        let view = item.diagnostic_code_name_projection().unwrap().unwrap();
        let before = view.located_bytes().collect::<Vec<_>>();
        let raw_ptr = view.raw_bytes().as_ptr();
        assert_eq!(
            view.component_literal_compatibility(
                Span::new(14, len, source.len()).unwrap(),
                target,
                End::Complete
            ),
            Ok(expected),
            "{source:?}"
        );
        assert_eq!(view.located_bytes().collect::<Vec<_>>(), before);
        assert_eq!(view.raw_bytes().as_ptr(), raw_ptr);
        assert_eq!(document.source_bytes(), source);
    }
    // Raw first-component requests may overlap whole-name leading layout.
    // Trimming that established name edge is valid, not an OutsideName error.
    let source = b" \tT-1\\ID:v;";
    let document = TmatsDocument::copy_source(source).unwrap();
    let item = document.raw_items().next().unwrap();
    let view = item.diagnostic_code_name_projection().unwrap().unwrap();
    assert_eq!(view.raw_span(), Span::new(0, 8, 11).unwrap());
    for (start, len, expected) in [
        (0, 3, C::Compatible),
        (1, 2, C::Compatible),
        (0, 1, C::Incompatible),
        (1, 1, C::Incompatible),
        (0, 6, C::Incompatible),
    ] {
        assert_eq!(
            view.component_literal_compatibility(
                Span::new(start, len, source.len()).unwrap(),
                b"T",
                End::Complete
            ),
            Ok(expected),
            "leading layout: start={start} len={len}"
        );
    }
    assert_eq!(document.source_bytes(), source);
}

/// Interpretations: INT-042
#[test]
fn eof_views_supply_actual_name_end_without_creating_a_presence_result() {
    let cases: &[(&[u8], usize, C)] = &[
        (b"COMMENT:x;T-1\\I", 1, C::Compatible),
        (b"COMMENT:x;T-1\\", 0, C::Compatible),
        (b"COMMENT:x;T-1\\ID:a", 2, C::Compatible),
        (b"COMMENT:x;T-1\\I:a", 1, C::Incompatible),
        (b"COMMENT:x;T-1\\ID2", 3, C::Incompatible),
        (b"COMMENT:x;T-1\\I\r", 2, C::Compatible),
    ];
    for &(source, len, expected) in cases {
        let document = TmatsDocument::copy_source(source).unwrap();
        let item = document.raw_items().nth(1).unwrap();
        let evidence = item.diagnostic_eof_name().unwrap().unwrap();
        assert_eq!(
            evidence.name().component_literal_compatibility(
                Span::new(14, len, source.len()).unwrap(),
                b"ID",
                evidence.name_end()
            ),
            Ok(expected),
            "{source:?}"
        );
        if let Some(requested) = evidence.colon_span() {
            assert_eq!(
                evidence.name().component_literal_compatibility(
                    requested,
                    b"ID",
                    evidence.name_end()
                ),
                Err(E::OutsideName {
                    requested,
                    name_span: evidence.name().raw_span()
                })
            );
        }
        assert!(item.raw_code_name().is_none());
        assert!(
            document
                .literal_name_candidates(b"T-1\\ID")
                .unwrap()
                .next()
                .is_none()
        );
        assert_eq!(document.source_bytes(), source);
    }
}

#[test]
fn outside_name_and_invalid_literal_requests_never_become_data_verdicts() {
    let document = TmatsDocument::copy_source(b"X:v;T-1\\ID:v;").unwrap();
    let item = document.raw_items().nth(1).unwrap();
    let view = item.diagnostic_code_name_projection().unwrap().unwrap();
    let name_span = Span::new(4, 6, 13).unwrap();
    for requested in [
        Span::new(3, 1, 13).unwrap(),
        Span::new(3, 7, 13).unwrap(),
        Span::new(4, 7, 13).unwrap(),
        Span::new(10, 1, 13).unwrap(),
        Span::new(11, 0, 13).unwrap(),
        Span::new(usize::MAX, 0, usize::MAX).unwrap(),
    ] {
        assert_eq!(
            view.component_literal_compatibility(requested, b"ID", End::Complete),
            Err(E::OutsideName {
                requested,
                name_span
            })
        );
    }
    for end in [End::Complete, End::EofSuffix] {
        for requested in [Span::new(8, 2, 13).unwrap(), Span::new(10, 0, 13).unwrap()] {
            assert_eq!(
                view.component_literal_compatibility(requested, b"", end),
                Err(E::Literal(L::EmptyLiteral))
            );
            assert_eq!(
                view.component_literal_compatibility(requested, b"I*", end),
                Err(E::Literal(L::InvalidLiteralByte { offset: 1 }))
            );
        }
    }
    assert_eq!(
        view.component_literal_compatibility(Span::new(10, 0, 13).unwrap(), b"ID", End::Complete),
        Ok(C::Incompatible)
    );
}

fn dp(observed: &[u8], target: &[u8], eof: bool) -> bool {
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
                let left = match observed[i] {
                    b'i' => b'I',
                    byte => byte,
                };
                if left == target[j] {
                    grid[i + 1][j + 1] = true;
                }
            }
        }
    }
    false
}

/// Interpretations: INT-036, INT-042
#[test]
fn generated_raw_components_match_independent_projection_and_reachability() {
    let omitted=b"\x00\x01\x02\x03\x04\x05\x06\x07\x08\x09\x0a\x0b\x0c\x0d\x0e\x0f\x10\x11\x12\x13\x14\x15\x16\x17\x18\x19\x1a\x1b\x1c\x1d\x1e\x1f\x7f";
    let alphabet = [b'I', b'i', b'D', b' ', b'\r', 0x80, 0xff];
    for len in 0..=4u32 {
        for encoded in 0..alphabet.len().pow(len) {
            let mut n = encoded;
            let mut component = vec![0; len as usize];
            for byte in &mut component {
                *byte = alphabet[n % alphabet.len()];
                n /= alphabet.len();
            }
            for end in [End::Complete, End::EofSuffix] {
                let mut source = b" \tT-1\\".to_vec();
                source.extend_from_slice(&component);
                let name_len = if end == End::Complete {
                    source.push(b' ');
                    source.len()
                } else {
                    source.len()
                };
                if end == End::Complete {
                    source.extend_from_slice(b":v;");
                }
                let document = TmatsDocument::copy_source(&source).unwrap();
                let item = document.raw_items().next().unwrap();
                let framed;
                let eof;
                let view = if end == End::Complete {
                    framed = item.diagnostic_code_name_projection().unwrap().unwrap();
                    &framed
                } else {
                    eof = item.diagnostic_eof_name().unwrap().unwrap();
                    eof.name()
                };
                let mut projected = source[..name_len]
                    .iter()
                    .enumerate()
                    .filter(|(_, byte)| !omitted.contains(byte))
                    .map(|(offset, &byte)| (offset, byte))
                    .collect::<Vec<_>>();
                while projected.first().is_some_and(|&(_, byte)| byte == b' ') {
                    projected.remove(0);
                }
                while projected.last().is_some_and(|&(_, byte)| byte == b' ') {
                    projected.pop();
                }
                let selected = projected
                    .into_iter()
                    .filter(|&(offset, _)| offset >= 6 && offset < 6 + component.len())
                    .map(|(_, byte)| byte)
                    .collect::<Vec<_>>();
                for target in [b"I".as_slice(), b"ID", b"IDI"] {
                    let expected = if dp(&selected, target, end == End::EofSuffix) {
                        C::Compatible
                    } else {
                        C::Incompatible
                    };
                    assert_eq!(
                        view.component_literal_compatibility(
                            Span::new(6, component.len(), source.len()).unwrap(),
                            target,
                            end
                        ),
                        Ok(expected),
                        "{source:?} {target:?} {end:?}"
                    );
                }
                assert_eq!(document.source_bytes(), source);
            }
        }
    }
}
