//! Storage/text composition driver ONLY, not a source/P activation reducer.
use super::super::inputs::{CoreTextPlan, PreparedCoreText, ReadyCoreText};
use super::*;
use crate::{
    active_index::ActiveIndex,
    paged_slots::{PagedSlots, Prepared as PageReady, Work},
};

type Owner = CoreMappedCandidate;
fn empty() -> Owner {
    MappedCandidate {
        state: JoinState::new(7),
        pending_summary: (),
        sequence: OwnedSetupSequence {
            pairs: Vec::new(),
            text_len: 0,
        },
        receipts: Vec::new(),
        witnesses: std::array::from_fn(|_| None),
    }
}
// Independent complete controls for this TEST driver. These are deliberately
// not the as-yet-unimplemented ActivationReady/P/routing inventory.
fn controls() -> usize {
    size_of::<Owner>()
        + size_of::<PagedSlots<Owner>>()
        + ActiveIndex::control_bytes().unwrap()
        + size_of::<CoreTextPlan<'_, '_, CorePayload>>()
        + size_of::<PreparedCoreText<'_, '_, CorePayload>>()
        + size_of::<ReadyCoreText<'_, '_, CorePayload>>()
        + size_of::<PageReady<Owner>>()
        + size_of::<crate::active_index::Prepared>()
}
fn heap(owner: &Owner) -> usize {
    inventory(owner) - size_of::<Owner>()
}
fn total(owners: &PagedSlots<Owner>, index: &ActiveIndex, w: &mut Work) -> usize {
    controls() + owners.heap_bytes() + index.managed_bytes().unwrap()
        - ActiveIndex::control_bytes().unwrap()
        + (0..owners.len())
            .map(|i| heap(owners.get_counted(i, w).unwrap()))
            .sum::<usize>()
}

#[test]
fn real_text_and_two_paged_stores_share_one_token_and_retained_commit() {
    let bytes = (0..257)
        .flat_map(|i| frame(i as u8, 1, if i % 2 == 0 { b"A:b;" } else { b"" }, false))
        .collect();
    let (mut reader, mut buf, pool) = reader(bytes);
    let mut b = ManagedBudget::new(1 << 26);
    let init = b.reserve(controls()).unwrap();
    let mut owners = PagedSlots::<Owner>::new();
    let mut index = ActiveIndex::new(&init, 257);
    let mut incoming = empty();
    init.commit(controls()).unwrap();
    let mut w = Work::default();
    let stale_page_plan = owners.plan_append(&mut w).unwrap();
    let mut first_body = None;
    println!(
        "aggregate test controls: {} B; plan {} B; staged {} B; ready {} B; owner slot {} B; radix fanout 16",
        controls(),
        size_of::<CoreTextPlan<'_, '_, CorePayload>>(),
        size_of::<PreparedCoreText<'_, '_, CorePayload>>(),
        size_of::<ReadyCoreText<'_, '_, CorePayload>>(),
        size_of::<Owner>()
    );
    for n in 0..257 {
        assert!(matches!(
            reader.next_packet_into(&mut buf, deadline()).unwrap(),
            Some(WholeEvent::Packet)
        ));
        let packet = CorePacketSource::new(&buf).unwrap();
        let obs = observation(packet);
        let old_charge = b.charged();
        let before_work = w.steps;
        let before_inputs = crate::work_counter::input_count();
        let op = owners.plan_append(&mut w).unwrap();
        let ip = index.plan_append(&mut w).unwrap();
        assert_eq!(owners.len(), index.next_owner());
        assert_eq!(ip.owner_count_before(), n);
        assert_eq!(ip.coordinate().owner(), n);
        assert_eq!(ip.coordinate().slot(), n);
        // Pin both header replacements. In particular index has already
        // removed its nested raw page header; subtracting it again is wrong.
        let ob = owners.planned_backing(op, &mut w).unwrap();
        assert_eq!(ob + size_of::<PageReady<Owner>>(), op.planned_peak());
        let ib = ip.planned_backing().unwrap();
        assert_eq!(
            ib + size_of::<crate::active_index::Prepared>(),
            ip.planned_peak()
        );
        let peak = {
            let text = incoming
                .plan_core_text(packet, obs, scope(), (b.limit(), b.charged()))
                .unwrap();
            text.planned_peak() + ob + ib
        };
        if matches!(n, 0 | 16 | 256) {
            // Planning itself allocates/copies nothing. Reserve before ANY
            // component's factory; refusal returns the same borrowed receiver.
            b.try_set_limit(old_charge + peak - 1).unwrap();
            assert!(b.reserve(peak).is_err());
            assert_eq!(owners.len(), n);
            assert_eq!(index.next_owner(), n);
            assert_eq!(incoming.sequence.pairs().len(), 0);
            assert_eq!(b.charged(), old_charge);
            b.try_set_limit(1 << 26).unwrap();
        }
        let text = incoming
            .plan_core_text(packet, obs, scope(), (b.limit(), b.charged()))
            .unwrap();
        let r = b.reserve(peak).unwrap();
        let pages = owners.prepare(op, &r, &mut w).unwrap();
        let membership = index.prepare(ip, &r, &mut w).unwrap();
        let staged = text.prepare(&r).unwrap();
        staged
            .check_peak(&r, pages.retained_bytes() + membership.retained_bytes())
            .unwrap();
        pages.validate_receiver(&owners, &mut w).unwrap();
        membership.validate_receiver(&index, &mut w).unwrap();
        let ready = staged.finish().unwrap(); // destroys temporary buffers
        let retained =
            ready.retained_bytes() + pages.retained_bytes() + membership.retained_bytes();
        assert_eq!(ready.retired_bytes(), 0);
        r.commit_replacing(retained, 0).unwrap();
        let event = ready.apply(); // stable incoming receiver, no second commit
        assert_eq!(event.kind(), SetupStreamEventKind::Started);
        pages.apply(
            &mut owners,
            std::mem::replace(&mut incoming, empty()),
            &mut w,
        );
        let key = membership.apply(&mut index, &mut w);
        assert_eq!(key, ip.coordinate());
        assert_eq!(b.charged(), old_charge + retained);
        // Independent inventory walks are OUTSIDE the measured operation.
        let work = w.steps;
        assert_eq!(b.charged(), total(&owners, &index, &mut Work::default()));
        if n == 0 {
            first_body = Some(
                owners.get_counted(0, &mut w).unwrap().sequence.pairs()[0]
                    .fragment()
                    .text_bytes()
                    .as_ptr(),
            );
        }
        assert_eq!(
            owners.get_counted(0, &mut w).unwrap().sequence.pairs()[0]
                .fragment()
                .text_bytes()
                .as_ptr(),
            first_body.unwrap()
        );
        assert!(work - before_work <= 256 * (usize::BITS as usize / 4 + 1));
        assert!(crate::work_counter::input_count() - before_inputs < 512);
    }
    assert!(matches!(
        owners.planned_backing(stale_page_plan, &mut w),
        Err(crate::paged_slots::Error::Inconsistent)
    ));
    // Storage-only removal: this test supplies NO semantic retirement authority.
    // Reusing physical slot zero must not reuse owner ordinal zero or page slack.
    let r = b.reserve(0).unwrap();
    let mut batch = index.batch(&mut w, |key| Ok(key.slot() == 0)).unwrap();
    batch.validate().unwrap();
    r.commit(0).unwrap();
    batch.apply();
    let reused = index.plan_append(&mut w).unwrap();
    assert_eq!(reused.coordinate().slot(), 0);
    assert_eq!(reused.coordinate().owner(), 257);
    assert_eq!(reused.owner_count_before(), owners.len());
    assert_eq!(reused.planned_backing().unwrap(), 0);
    drop(buf);
    drop(reader);
    drop(pool);
    // Move the outer store AFTER every receiver-bound ready has been consumed;
    // root wraps preserved earlier leaves and retained evidence is fully owned.
    let moved = owners;
    assert_eq!(
        moved.get_counted(0, &mut w).unwrap().sequence.pairs()[0]
            .fragment()
            .text_bytes(),
        b"A:b;"
    );
    assert!(matches!(
        moved.get_counted(256, &mut w).unwrap().receipts[0].payload,
        CorePayload::Packet(_)
    ));
    let charged = b.charged();
    drop(moved);
    drop(index);
    drop(incoming);
    assert_eq!(b.charged(), charged);
    b.try_release(charged).unwrap();
}

#[test]
fn combined_peak_keeps_input_and_page_slack_live_and_refusal_preserves_the_slot() {
    let (mut reader, mut buf, _) = reader(frame(10, 1, b"A:b;", false));
    reader.next_packet_into(&mut buf, deadline()).unwrap();
    let packet = CorePacketSource::new(&buf).unwrap();
    let mut b = ManagedBudget::new(1 << 24);
    let mut incoming = Owner::admit_core(7, &mut b).unwrap();
    let original = snapshot(&incoming, &b);
    let mut w = Work::default();
    let owners = PagedSlots::<Owner>::new();
    let op = owners.plan_append(&mut w).unwrap();
    for (extra_inputs, extra_pages) in [(true, false), (false, true)] {
        let text = incoming
            .plan_core_text(
                packet,
                observation(packet),
                scope(),
                (b.limit(), b.charged()),
            )
            .unwrap();
        // Full operation headers paid here as temporaries in this test, unlike
        // the singleton-prepaid driver above. Actual excess must still refuse.
        let planned = text.planned_peak() + op.planned_peak();
        b.try_set_limit(b.charged() + planned).unwrap();
        let r = b.reserve(planned).unwrap();
        let page = owners
            .prepare_with_capacities_for_test(
                op,
                &r,
                &mut w,
                if extra_pages { 4096 } else { 16 },
                16,
            )
            .unwrap();
        let staged = text
            .prepare_with(
                &r,
                |p, c, r| {
                    let mut inputs = inputs::TemporaryInputs::build(p, c, r)?;
                    if extra_inputs {
                        inputs.pieces.try_reserve_exact(8192).unwrap();
                    }
                    Ok(inputs)
                },
                inputs::default_buffers,
            )
            .unwrap();
        assert!(matches!(
            staged.check_peak(&r, page.actual_peak().unwrap()),
            Err(AdmissionError::BudgetExhausted {
                phase: AdmissionPhase::ActualCapacity,
                ..
            })
        ));
        drop(staged);
        drop(page);
        drop(r);
        assert!(snapshot(&incoming, &b) == original);
        assert_eq!(owners.len(), 0);
        b.try_set_limit(1 << 24).unwrap();
    }
    // Unwind after ALL builds: no text/receipt/state was installed early.
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let text = incoming
            .plan_core_text(
                packet,
                observation(packet),
                scope(),
                (b.limit(), b.charged()),
            )
            .unwrap();
        let r = b.reserve(text.planned_peak() + op.planned_peak()).unwrap();
        let page = owners.prepare(op, &r, &mut w).unwrap();
        let staged = text.prepare(&r).unwrap();
        staged.check_peak(&r, page.actual_peak().unwrap()).unwrap();
        panic!("last-target abort before publication");
    }));
    assert!(result.is_err());
    assert!(snapshot(&incoming, &b) == original);
    // Same packet, same incoming slot, explicit retry through the unchanged wrapper.
    incoming
        .append_core_packet(packet, observation(packet), scope(), &mut b)
        .unwrap();
    assert_eq!(b.charged(), inventory(&incoming));
}

#[test]
fn composition_refuses_no_text_without_mutating_the_incoming_slot() {
    let (mut reader, mut buf, _) = reader(frame(10, 2, b"", false));
    reader.next_packet_into(&mut buf, deadline()).unwrap();
    let packet = CorePacketSource::new(&buf).unwrap();
    let mut b = ManagedBudget::new(1 << 24);
    let mut incoming = Owner::admit_core(7, &mut b).unwrap();
    let old = snapshot(&incoming, &b);
    assert!(matches!(
        incoming.plan_core_text(
            packet,
            observation(packet),
            scope(),
            (b.limit(), b.charged())
        ),
        Err(AdmissionError::InconsistentBuild)
    ));
    assert!(snapshot(&incoming, &b) == old);
}

#[test]
fn aggregate_finish_rejects_tampered_receiver_and_pending_without_a_wrapper_commit() {
    let (mut r, mut buf, _) = reader(frame(10, 1, b"A:b;", false));
    r.next_packet_into(&mut buf, deadline()).unwrap();
    let packet = CorePacketSource::new(&buf).unwrap();
    let mut b = ManagedBudget::new(1 << 24);
    let mut incoming = Owner::admit_core(7, &mut b).unwrap();
    let before = snapshot(&incoming, &b);
    for receiver in [true, false] {
        let plan = incoming
            .plan_core_text(
                packet,
                observation(packet),
                scope(),
                (b.limit(), b.charged()),
            )
            .unwrap();
        let token = b.reserve(plan.planned_peak()).unwrap();
        let mut staged = plan.prepare(&token).unwrap();
        staged.check_peak(&token, 0).unwrap();
        if receiver {
            staged.corrupt_receiver_for_test();
        } else {
            staged.corrupt_pending_for_test();
        }
        // No commit_text wrapper will revalidate this path. finish itself MUST
        // refuse before any enclosing commit or ReadyCoreText::apply is possible.
        assert!(matches!(
            staged.finish(),
            Err(AdmissionError::InconsistentBuild)
        ));
        drop(token);
        assert!(snapshot(&incoming, &b) == before);
    }
    incoming
        .append_core_packet(packet, observation(packet), scope(), &mut b)
        .unwrap();
    assert_eq!(b.charged(), inventory(&incoming));
}
