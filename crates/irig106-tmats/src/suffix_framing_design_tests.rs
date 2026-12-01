//! Executable DESIGN model, not the future source-bound/page-store implementation.
//! INT-035 / 106-24R1 Ch9 section 9.4.2 p.9-2 literal framing.
use crate::{FramedRegion, Span, framing::FramedRegions};

#[derive(Default)]
struct Model {
    end: usize,
    start: usize,
    colon: Option<usize>,
    // Test report only: Vec growth is NOT the proposed bounded page store.
    completed: Vec<FramedRegion>,
    byte_visits: usize,
}
impl Model {
    fn append(&mut self, incoming: &[u8]) {
        for &byte in incoming {
            self.byte_visits += 1;
            let offset = self.end;
            self.end = self.end.checked_add(1).unwrap();
            if byte == b';' {
                let raw = Span::new(self.start, self.end - self.start, self.end).unwrap();
                self.completed
                    .push(FramedRegion::scanned(raw, self.colon, true).unwrap());
                self.start = self.end;
                self.colon = None;
            } else if byte == b':' && self.colon.is_none() {
                self.colon = Some(offset - self.start);
            }
        }
    }
    fn suffix(&self) -> Option<FramedRegion> {
        (self.end > self.start).then(|| {
            FramedRegion::scanned(
                Span::new(self.start, self.end - self.start, self.end).unwrap(),
                None,
                false,
            )
            .unwrap()
        })
    }
    fn assert_oracle(&self, whole: &[u8]) {
        let actual: Vec<_> = self
            .completed
            .iter()
            .copied()
            .chain(self.suffix())
            .collect();
        let expected: Vec<_> = FramedRegions::new(whole).collect();
        assert_eq!(actual, expected);
    }
}

#[test]
fn suffix_design_matches_whole_source_for_every_small_input_and_partition() {
    let alphabet = [b'a', b':', b';', 0xff];
    for len in 0..=6 {
        for mut spelling in 0..4_usize.pow(len as u32) {
            let mut raw = vec![0; len];
            for byte in &mut raw {
                *byte = alphabet[spelling % 4];
                spelling /= 4;
            }
            for cuts in 0..(1_usize << len.saturating_sub(1)) {
                let mut model = Model::default();
                let mut start = 0;
                for end in 1..=len {
                    if end == len || cuts & (1 << (end - 1)) != 0 {
                        model.append(&[]);
                        let before = model.byte_visits;
                        model.append(&raw[start..end]);
                        assert_eq!(model.byte_visits - before, end - start);
                        model.assert_oracle(&raw[..end]);
                        start = end;
                    }
                }
                model.append(&[]);
                model.assert_oracle(&raw);
                assert_eq!(model.byte_visits, raw.len());
            }
        }
    }
}

#[test]
fn suffix_design_retains_hidden_first_colon_until_real_termination() {
    let mut model = Model::default();
    model.append(b"A:b");
    assert!(model.suffix().unwrap().colon_span().is_none());
    model.append(b":c;");
    assert_eq!(model.completed.len(), 1);
    let frame = model.completed[0];
    assert_eq!(frame.colon_span().unwrap(), Span::new(1, 1, 6).unwrap());
    assert_eq!(frame.value_span().unwrap(), Span::new(2, 3, 6).unwrap());
    model.append(b"BROKEN");
    model.append(b":v;");
    assert_eq!(model.completed[1].colon_span().unwrap().start(), 12);
    model.assert_oracle(b"A:b:c;BROKEN:v;");
}

#[test]
fn suffix_design_many_tiny_appends_visit_only_new_bytes_even_without_semicolons() {
    for pattern in [b"x".as_slice(), b";", b"A:b;", b":::x"] {
        let mut model = Model::default();
        let mut whole = Vec::new(); // Oracle storage is outside counted model work.
        for i in 0..65_536 {
            let byte = pattern[i % pattern.len()];
            whole.push(byte);
            let before = model.byte_visits;
            let old_completed = model.completed.len();
            model.append(std::slice::from_ref(&byte));
            assert_eq!(model.byte_visits - before, 1);
            assert!(model.completed.len() - old_completed <= 1);
            let before_empty = model.byte_visits;
            model.append(&[]);
            assert_eq!(model.byte_visits, before_empty);
        }
        assert_eq!(model.byte_visits, 65_536);
        model.assert_oracle(&whole); // Whole-source scan only once, after the run.
    }
}
