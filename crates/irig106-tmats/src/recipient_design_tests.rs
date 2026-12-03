//! Allocating logical oracle for the recipient integration CONTRACT ONLY.
//! Test IDs/owner tags are not source authority; no production P or role-31
//! constructor, finite-storage/payment proof, allocator or work gate is supplied.
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum Input {
    Packet {
        channel: Option<u16>,
        text_owner: Option<u8>,
        loss: bool,
    },
    // Abstract already-established seal, not a caller trust flag in production.
    Seal(u16),
    Terminal,
    Pause,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Evidence {
    pub(crate) id: usize,
    pub(crate) channel: Option<u16>,
    pub(crate) loss: bool,
}
#[derive(Clone, Debug, Eq, PartialEq)]
struct Receipt {
    id: usize,
    owner: u8,
    channel: u16,
    inherited: usize,
    closed_by: Option<usize>,
    sealed: bool,
    events: Vec<Evidence>,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Resolution {
    sealed_receipt: usize,
    at: usize,
    terminal: bool,
}
#[derive(Clone, Debug, Default, Eq, PartialEq)]
struct Context {
    pending: Vec<Evidence>,
    receipts: Vec<Receipt>,
    recent: BTreeMap<u16, usize>,
    resolutions: Vec<Resolution>,
    terminal: bool,
}
impl Context {
    fn preview(&mut self, id: usize, input: Input) -> Result<(), ()> {
        if input == Input::Pause {
            return Ok(());
        }
        if self.terminal {
            return Err(());
        }
        match input {
            Input::Packet {
                channel,
                text_owner,
                loss,
            } => {
                if let Some(sealed_receipt) = channel.and_then(|c| self.recent.remove(&c)) {
                    // Resolving the first same-channel observation is NOT proof
                    // of a positive continuous follower or a role-31 installation.
                    self.resolutions.push(Resolution {
                        sealed_receipt,
                        at: id,
                        terminal: false,
                    });
                }
                if let Some(owner) = text_owner {
                    let channel = channel.ok_or(())?;
                    let events = if let Some(last) = self.receipts.last_mut() {
                        last.closed_by = Some(id);
                        Vec::new()
                    } else {
                        std::mem::take(&mut self.pending)
                    };
                    self.receipts.push(Receipt {
                        id,
                        owner,
                        channel,
                        inherited: events.len(),
                        closed_by: None,
                        sealed: false,
                        events,
                    });
                }
                let destination = self
                    .receipts
                    .last_mut()
                    .map_or(&mut self.pending, |r| &mut r.events);
                destination.push(Evidence { id, channel, loss });
            }
            Input::Seal(channel) => {
                let last = self
                    .receipts
                    .iter_mut()
                    .rev()
                    .find(|r| r.channel == channel)
                    .ok_or(())?;
                if !last.sealed {
                    last.sealed = true;
                    assert!(self.recent.insert(channel, last.id).is_none());
                }
            }
            Input::Terminal => {
                for sealed_receipt in self.recent.values().copied() {
                    self.resolutions.push(Resolution {
                        sealed_receipt,
                        at: id,
                        terminal: true,
                    });
                }
                self.recent.clear();
                self.terminal = true;
            }
            Input::Pause => unreachable!(),
        }
        Ok(())
    }
    fn attempt(&mut self, id: usize, input: Input, refuse_last: bool) -> Result<(), ()> {
        // MODEL snapshots deliberately allocate; production uses prepaid staging.
        let mut ready = self.clone();
        ready.preview(id, input)?;
        if refuse_last {
            return Err(());
        }
        *self = ready;
        Ok(())
    }
}
fn text(channel: u16, owner: u8) -> Input {
    Input::Packet {
        channel: Some(channel),
        text_owner: Some(owner),
        loss: false,
    }
}
fn ordinary(channel: Option<u16>, loss: bool) -> Input {
    Input::Packet {
        channel,
        text_owner: None,
        loss,
    }
}
// Shared OFFLINE range oracle. It derives boundaries from the accepted log,
// independently of both the model reducer and the production recipient code.
#[derive(Debug)]
pub(crate) struct OfflineInterval {
    pub(crate) receipt: Option<(usize, u16, u8)>,
    pub(crate) closed_by: Option<usize>,
    pub(crate) inherited: usize,
    pub(crate) events: Vec<Evidence>,
}
pub(crate) fn offline_intervals(accepted: &[(usize, Input)]) -> Vec<OfflineInterval> {
    let text: Vec<_> = accepted
        .iter()
        .filter_map(|&(id, input)| match input {
            Input::Packet {
                channel: Some(ch),
                text_owner: Some(owner),
                ..
            } => Some((id, ch, owner)),
            _ => None,
        })
        .collect();
    let packets: Vec<_> = accepted
        .iter()
        .filter_map(|&(id, input)| match input {
            Input::Packet { channel, loss, .. } => Some(Evidence { id, channel, loss }),
            _ => None,
        })
        .collect();
    if text.is_empty() {
        return vec![OfflineInterval {
            receipt: None,
            closed_by: None,
            inherited: 0,
            events: packets,
        }];
    }
    text.iter()
        .enumerate()
        .map(|(i, &receipt)| {
            let start = if i == 0 { 0 } else { receipt.0 };
            let end = text.get(i + 1).map_or(usize::MAX, |t| t.0);
            OfflineInterval {
                receipt: Some(receipt),
                closed_by: text.get(i + 1).map(|t| t.0),
                inherited: if i == 0 {
                    packets.iter().filter(|e| e.id < receipt.0).count()
                } else {
                    0
                },
                events: packets
                    .iter()
                    .copied()
                    .filter(|e| start <= e.id && e.id < end)
                    .collect(),
            }
        })
        .collect()
}
fn check_partition(context: &Context, accepted: &[(usize, Input)]) {
    let intervals = offline_intervals(accepted);
    if context.receipts.is_empty() {
        assert_eq!(intervals.len(), 1);
        assert!(intervals[0].receipt.is_none());
        assert_eq!(context.pending, intervals[0].events);
    } else {
        assert!(context.pending.is_empty());
        assert_eq!(context.receipts.len(), intervals.len());
        for (actual, expected) in context.receipts.iter().zip(&intervals) {
            assert_eq!(
                Some((actual.id, actual.channel, actual.owner)),
                expected.receipt
            );
            assert_eq!(actual.events, expected.events);
            assert_eq!(actual.closed_by, expected.closed_by);
            assert_eq!(actual.inherited, expected.inherited);
        }
    }
    let assigned: Vec<_> = context
        .pending
        .iter()
        .chain(context.receipts.iter().flat_map(|r| r.events.iter()))
        .copied()
        .collect();
    let packets: Vec<_> = accepted
        .iter()
        .filter_map(|&(id, input)| match input {
            Input::Packet { channel, loss, .. } => Some(Evidence { id, channel, loss }),
            _ => None,
        })
        .collect();
    assert_eq!(
        assigned, packets,
        "no gap or double assignment, including unknown/loss flags"
    );
}

#[test]
fn recipient_intervals_match_offline_ranges_after_every_short_trace_and_refused_retry() {
    let alphabet = [
        ordinary(Some(7), false),
        ordinary(None, true),
        text(7, 0),
        text(8, 1),
        Input::Seal(7),
        Input::Terminal,
        Input::Pause,
    ];
    for len in 0..=5 {
        for mut encoded in 0..alphabet.len().pow(len) {
            let mut context = Context::default();
            let mut accepted = Vec::new();
            for id in 0..len as usize {
                let input = alphabet[encoded % alphabet.len()];
                encoded /= alphabet.len();
                let before = context.clone();
                assert!(context.attempt(id, input, true).is_err());
                assert_eq!(context, before, "last-stage refusal must be atomic");
                if context.attempt(id, input, false).is_ok() {
                    accepted.push((id, input));
                } else {
                    assert_eq!(context, before);
                }
                check_partition(&context, &accepted);
            }
        }
    }
}
#[test]
fn channels_share_one_recipient_while_contexts_and_pending_preludes_stay_separate() {
    let mut a = Context::default();
    let mut b = Context::default();
    let inputs = [
        ordinary(None, true),
        text(7, 0),
        ordinary(Some(8), false),
        text(8, 1),
        text(8, 1),
    ];
    let mut accepted = Vec::new();
    for (id, input) in inputs.into_iter().enumerate() {
        a.attempt(id, input, false).unwrap();
        accepted.push((id, input));
        check_partition(&a, &accepted);
        assert_eq!(b, Context::default());
    }
    assert_eq!(a.receipts[0].inherited, 1);
    assert_eq!(
        a.receipts[0]
            .events
            .iter()
            .map(|e| e.id)
            .collect::<Vec<_>>(),
        vec![0, 1, 2]
    );
    assert_eq!(
        a.receipts[1]
            .events
            .iter()
            .map(|e| e.id)
            .collect::<Vec<_>>(),
        vec![3]
    );
    assert_eq!(
        a.receipts[2]
            .events
            .iter()
            .map(|e| e.id)
            .collect::<Vec<_>>(),
        vec![4]
    );
    // Same physical-looking owner/channel tags in a second test context do not
    // merge the streams. These tags do not authenticate a real producer context.
    b.attempt(0, text(7, 0), false).unwrap();
    assert_eq!(a.receipts.len(), 3);
    assert_eq!(b.receipts.len(), 1);
}
#[test]
fn recent_seal_resolves_the_first_same_channel_event_after_summary_handoff() {
    let mut context = Context::default();
    for (id, input) in [
        text(7, 0),
        Input::Seal(7),
        text(8, 1),
        ordinary(None, true),
        Input::Pause,
        ordinary(Some(7), false),
        ordinary(Some(7), false),
    ]
    .into_iter()
    .enumerate()
    {
        context.attempt(id, input, false).unwrap();
        if (1..5).contains(&id) {
            assert_eq!(context.recent.get(&7), Some(&0));
            assert!(context.resolutions.is_empty());
        }
    }
    assert_eq!(
        context.resolutions,
        vec![Resolution {
            sealed_receipt: 0,
            at: 5,
            terminal: false
        }]
    );
    assert_eq!(context.receipts[0].events.len(), 1);
    assert_eq!(
        context.receipts[1]
            .events
            .iter()
            .map(|e| e.id)
            .collect::<Vec<_>>(),
        vec![2, 3, 5, 6]
    );
    assert!(context.recent.is_empty());
}
#[test]
fn terminal_reports_pending_without_a_receipt_and_closes_links_without_a_successor() {
    let mut pre = Context::default();
    pre.attempt(0, ordinary(None, true), false).unwrap();
    pre.attempt(1, Input::Terminal, false).unwrap();
    assert!(pre.receipts.is_empty());
    assert_eq!(pre.pending.len(), 1);
    let mut context = Context::default();
    context.attempt(0, text(7, 0), false).unwrap();
    context.attempt(1, Input::Seal(7), false).unwrap();
    let before = context.clone();
    assert!(context.attempt(2, Input::Terminal, true).is_err());
    assert_eq!(context, before);
    context.attempt(2, Input::Terminal, false).unwrap();
    assert_eq!(context.receipts[0].closed_by, None);
    assert_eq!(
        context.resolutions,
        vec![Resolution {
            sealed_receipt: 0,
            at: 2,
            terminal: true
        }]
    );
    assert!(context.recent.is_empty());
    let after = context.clone();
    assert!(context.attempt(3, text(7, 1), false).is_err());
    assert_eq!(context, after);
}

#[test]
fn a_single_text_delivery_resolves_the_old_link_and_hands_off_only_on_success() {
    let mut context = Context::default();
    context.attempt(0, text(7, 0), false).unwrap();
    context.attempt(1, Input::Seal(7), false).unwrap();
    context.attempt(2, ordinary(None, true), false).unwrap();
    let before = context.clone();
    assert!(context.attempt(3, text(7, 1), true).is_err());
    assert_eq!(context, before);
    context.attempt(3, text(7, 1), false).unwrap();
    assert_eq!(context.receipts[0].closed_by, Some(3));
    assert_eq!(
        context.receipts[0]
            .events
            .iter()
            .map(|e| e.id)
            .collect::<Vec<_>>(),
        vec![0, 2]
    );
    assert_eq!(
        context.receipts[1]
            .events
            .iter()
            .map(|e| e.id)
            .collect::<Vec<_>>(),
        vec![3]
    );
    assert_eq!(
        context.resolutions,
        vec![Resolution {
            sealed_receipt: 0,
            at: 3,
            terminal: false
        }]
    );
    assert!(context.recent.is_empty());
}
#[test]
fn seal_does_not_close_a_summary_or_rearm_a_consumed_recent_seal_link() {
    let mut context = Context::default();
    context.attempt(0, text(7, 0), false).unwrap();
    context.attempt(1, Input::Seal(7), false).unwrap();
    for id in 2..1026 {
        // Direct MODEL preview avoids quadratic snapshot allocations here;
        // this is not a production work-counter or allocator assertion.
        context.preview(id, ordinary(None, true)).unwrap();
    }
    assert_eq!(context.recent.get(&7), Some(&0));
    assert_eq!(context.receipts[0].closed_by, None);
    assert_eq!(context.receipts[0].events.len(), 1025);
    context
        .attempt(1026, ordinary(Some(7), false), false)
        .unwrap();
    context.attempt(1027, Input::Seal(7), false).unwrap();
    assert!(context.recent.is_empty());
    assert_eq!(context.resolutions.len(), 1);
    assert_eq!(context.receipts[0].closed_by, None);
}
