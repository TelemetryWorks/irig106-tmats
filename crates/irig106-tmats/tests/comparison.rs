//! Byte-comparison oracles, not code-name validation or interpretation.

use irig106_tmats::eq_ascii_case_insensitive;

// Literal equivalence classes: lowercase ASCII maps to uppercase; all other
// bytes retain their value. No production helper constructs this oracle.
const CLASSES: &[u8; 256] = b"\x00\x01\x02\x03\x04\x05\x06\x07\x08\x09\x0a\x0b\x0c\x0d\x0e\x0f\
    \x10\x11\x12\x13\x14\x15\x16\x17\x18\x19\x1a\x1b\x1c\x1d\x1e\x1f\
    \x20\x21\x22\x23\x24\x25\x26\x27\x28\x29\x2a\x2b\x2c\x2d\x2e\x2f\
    \x30\x31\x32\x33\x34\x35\x36\x37\x38\x39\x3a\x3b\x3c\x3d\x3e\x3f\
    \x40\x41\x42\x43\x44\x45\x46\x47\x48\x49\x4a\x4b\x4c\x4d\x4e\x4f\
    \x50\x51\x52\x53\x54\x55\x56\x57\x58\x59\x5a\x5b\x5c\x5d\x5e\x5f\
    \x60\x41\x42\x43\x44\x45\x46\x47\x48\x49\x4a\x4b\x4c\x4d\x4e\x4f\
    \x50\x51\x52\x53\x54\x55\x56\x57\x58\x59\x5a\x7b\x7c\x7d\x7e\x7f\
    \x80\x81\x82\x83\x84\x85\x86\x87\x88\x89\x8a\x8b\x8c\x8d\x8e\x8f\
    \x90\x91\x92\x93\x94\x95\x96\x97\x98\x99\x9a\x9b\x9c\x9d\x9e\x9f\
    \xa0\xa1\xa2\xa3\xa4\xa5\xa6\xa7\xa8\xa9\xaa\xab\xac\xad\xae\xaf\
    \xb0\xb1\xb2\xb3\xb4\xb5\xb6\xb7\xb8\xb9\xba\xbb\xbc\xbd\xbe\xbf\
    \xc0\xc1\xc2\xc3\xc4\xc5\xc6\xc7\xc8\xc9\xca\xcb\xcc\xcd\xce\xcf\
    \xd0\xd1\xd2\xd3\xd4\xd5\xd6\xd7\xd8\xd9\xda\xdb\xdc\xdd\xde\xdf\
    \xe0\xe1\xe2\xe3\xe4\xe5\xe6\xe7\xe8\xe9\xea\xeb\xec\xed\xee\xef\
    \xf0\xf1\xf2\xf3\xf4\xf5\xf6\xf7\xf8\xf9\xfa\xfb\xfc\xfd\xfe\xff";

/// Requirements: L3-READ-008
#[test]
fn ascii_comparison_all_byte_pairs_match_literal_classes() {
    for left in 0..=u8::MAX {
        for right in 0..=u8::MAX {
            let expected = CLASSES[usize::from(left)] == CLASSES[usize::from(right)];
            assert_eq!(
                eq_ascii_case_insensitive(&[left], &[right]),
                expected,
                "byte pair {left:02x}/{right:02x}"
            );
        }
    }
}

/// Requirements: L3-READ-008
#[test]
fn ascii_comparison_changes_no_source() {
    let cases: &[(&[u8], &[u8], bool)] = &[
        (b"", b"", true),
        (b"R-1\\tK1-3", b"r-1\\Tk1-3", true),
        (b"MiXeD link", b"mixed LINK", true),
        (b"a", b"", false),
        (b"a", b"ab", false),
        (b"a b", b"ab", false),
        (b" a", b"a", false),
        (b"a ", b"a", false),
        (b"a\tb", b"ab", false),
        (b"a\r\nb", b"ab", false),
        (b"[", b"{", false),
        (b"@", b"`", false),
        (b"a\0B", b"A\0b", true),
        (b"\xffa", b"\xffA", true),
        (b"\xc0", b"\xe0", false),
        (b"\xc3\x89", b"\xc3\xa9", false),
    ];
    for &(left, right, expected) in cases {
        let left_before = left.to_vec();
        let right_before = right.to_vec();
        assert_eq!(eq_ascii_case_insensitive(left, right), expected);
        assert_eq!(eq_ascii_case_insensitive(right, left), expected);
        assert_eq!(left, left_before);
        assert_eq!(right, right_before);
    }
}
