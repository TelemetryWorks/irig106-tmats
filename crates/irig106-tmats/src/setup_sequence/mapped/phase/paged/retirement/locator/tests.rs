use super::*;
use crate::budget::ManagedBudget;

fn controls() -> usize {
    size_of::<Locator>() + size_of::<Plan>() + size_of::<Prepared>() + size_of::<Install<'_>>()
}
fn inventory(l: &Locator) -> usize {
    fn walk(n: &Node) -> usize {
        match n {
            Node::Leaf(v) => v.capacity() * size_of::<Cell>(),
            Node::Branch(v) => {
                v.capacity() * size_of::<Option<Node>>()
                    + v.iter().flatten().map(walk).sum::<usize>()
            }
        }
    }
    controls() + l.root.iter().flatten().map(walk).sum::<usize>()
}
pub(crate) fn heap_inventory(l: &Locator) -> usize {
    inventory(l) - controls()
}
fn snapshot(l: &Locator) -> String {
    format!("{l:?}")
}
fn fixture() -> (Locator, ManagedBudget) {
    let mut b = ManagedBudget::new(1 << 28);
    let l = Locator::new();
    b.reserve(controls()).unwrap().commit(controls()).unwrap();
    (l, b)
}
fn add(l: &mut Locator, b: &mut ManagedBudget, c: u16, newest: usize) {
    let p = l.plan(c).unwrap();
    let r = b.reserve(p.backing()).unwrap();
    let ready = l.prepare(p, &r).unwrap();
    let retained = ready.retained();
    let install = ready.install(l).unwrap();
    r.check_actual(retained).unwrap();
    r.commit_replacing(retained, 0).unwrap();
    install.apply(newest);
    assert_eq!(l.heap_bytes() + controls(), b.charged());
}
#[test]
fn all_u16_channels_keep_exact_newest_and_constant_path_work() {
    let (mut l, mut b) = fixture();
    for c in 0..=u16::MAX {
        let old = crate::work_counter::page_count();
        let p = l.plan(c).unwrap();
        // Independent nibble-boundary arithmetic: the first setup pays two
        // branches; each 256-key block adds a branch; each 16-key block a leaf.
        let branches = usize::from(c % 4096 == 0) + usize::from(c % 256 == 0);
        let leaves = usize::from(c % 16 == 0);
        assert_eq!(
            p.backing(),
            branches * 16 * size_of::<Option<Node>>() + leaves * 16 * size_of::<Cell>()
        );
        add(&mut l, &mut b, c, usize::from(c));
        assert_eq!(l.cell(c).unwrap().unwrap().newest, Some(usize::from(c)));
        assert!(crate::work_counter::page_count() - old <= 24);
        if c % 256 == 0 || c == u16::MAX {
            assert_eq!(inventory(&l), b.charged());
        }
    }
    for c in 0..=u16::MAX {
        assert_eq!(l.cell(c).unwrap().unwrap().newest, Some(usize::from(c)));
    }
    // Full-key population never changes the four-nibble lookup bound.
    let old = crate::work_counter::page_count();
    for c in [0, 17, 255, 4096, 32768, u16::MAX] {
        l.cell(c).unwrap();
    }
    assert_eq!(crate::work_counter::page_count() - old, 18);
}
#[test]
fn full_peak_refuses_before_both_factories_and_retry_charges_actual_pages_only() {
    for prefix in [vec![], vec![0], vec![0, 16], vec![0, 256], vec![0, 4096]] {
        let (mut l, mut b) = fixture();
        for &c in &prefix {
            add(&mut l, &mut b, c, usize::from(c));
        }
        let next = match prefix.last() {
            None => 0,
            Some(c) => c + 256,
        };
        let p = l.plan(next).unwrap();
        assert!(p.backing() > 0);
        let before = snapshot(&l);
        let charged = b.charged();
        b.try_set_limit(charged + p.backing() - 1).unwrap();
        // No prepare/factory can execute after the failed enclosing reserve.
        let refused = (|| {
            let r = b.reserve(p.backing())?;
            let _ = l.prepare_with(
                p,
                &r,
                |_| panic!("branch before full peak"),
                |_| panic!("leaf before full peak"),
            );
            Ok::<_, crate::BudgetExhausted>(())
        })();
        assert!(refused.is_err());
        assert_eq!(snapshot(&l), before);
        assert_eq!(b.charged(), charged);
        b.try_set_limit(charged + p.backing()).unwrap();
        add(&mut l, &mut b, next, 999);
        assert_eq!(b.charged(), inventory(&l));
        assert_eq!(l.cell(next).unwrap().unwrap().newest, Some(999));
    }
}
#[test]
fn actual_leaf_and_branch_slack_refuses_atomically_then_explicit_retry_succeeds() {
    for branch_slack in [false, true] {
        let (mut l, mut b) = fixture();
        let p = l.plan(0x1234).unwrap();
        let before = snapshot(&l);
        let charged = b.charged();
        b.try_set_limit(charged + p.backing()).unwrap();
        {
            let r = b.reserve(p.backing()).unwrap();
            let ready = l
                .prepare_with(
                    p,
                    &r,
                    |n| empty(n + usize::from(branch_slack) * 32),
                    |n| empty(n + usize::from(!branch_slack) * 32),
                )
                .unwrap();
            assert!(ready.retained() > p.backing());
            assert!(r.check_actual(ready.retained()).is_err());
        }
        assert_eq!(snapshot(&l), before);
        assert_eq!(b.charged(), charged);
        add(&mut l, &mut b, 0x1234, 1);
        assert_eq!(b.charged(), inventory(&l));
    }
}
#[test]
fn foreign_stale_and_invalid_pages_refuse_without_mutation() {
    let (mut l, mut b) = fixture();
    let mut foreign = Locator::new();
    let p = l.plan(0x1234).unwrap();
    let before = snapshot(&l);
    for short_branch in [false, true] {
        let r = b.reserve(p.backing()).unwrap();
        let ready = l.prepare_with(
            p,
            &r,
            |n| empty(if short_branch { n - 1 } else { n }),
            |n| empty(if short_branch { n } else { n - 1 }),
        );
        assert!(matches!(ready, Err(Error::Inconsistent)));
        assert_eq!(snapshot(&l), before);
    }
    {
        let r = b.reserve(p.backing()).unwrap();
        let ready = l.prepare(p, &r).unwrap();
        assert!(matches!(
            ready.install(&mut foreign),
            Err(Error::Inconsistent)
        ));
    }
    add(&mut l, &mut b, 0x1234, 1);
    let r = b.reserve(p.backing()).unwrap();
    assert!(matches!(l.prepare(p, &r), Err(Error::Inconsistent)));
}
#[test]
fn existing_path_capacity_guards_refuse_before_any_factory_or_generation() {
    for depth in 0..3 {
        let (mut l, mut b) = fixture();
        add(&mut l, &mut b, 0, 0);
        let mut node = l.root[0].as_mut().unwrap();
        for _ in 0..depth {
            let Node::Branch(v) = node else { panic!() };
            node = v[0].as_mut().unwrap();
        }
        // Impossible via checked construction; pins the no-allocation-after-
        // commit shape invariant even under an internal corruption regression.
        match node {
            Node::Branch(v) => {
                v.truncate(1);
                v.shrink_to_fit();
            }
            Node::Leaf(v) => {
                v.truncate(1);
                v.shrink_to_fit();
            }
        }
        let before = snapshot(&l);
        assert!(matches!(l.plan(0), Err(Error::Inconsistent)));
        assert!(matches!(l.cell(0), Err(Error::Inconsistent)));
        assert_eq!(snapshot(&l), before);
    }
}
#[test]
fn overwrite_newest_preserves_channel_pending_list_and_never_allocates() {
    let (mut l, mut b) = fixture();
    add(&mut l, &mut b, 7, 1);
    l.channel(7, super::super::queues::Publication::for_test())
        .unwrap()
        .pending = List {
        head: Some(0),
        tail: Some(1),
        len: 2,
    };
    let old = l.heap_bytes();
    add(&mut l, &mut b, 7, 2);
    assert_eq!(l.heap_bytes(), old);
    assert_eq!(l.cell(7).unwrap().unwrap().newest, Some(2));
    assert_eq!(l.cell(7).unwrap().unwrap().pending.len, 2);
    let r = b.reserve(0).unwrap();
    let ready = l
        .prepare_with(
            l.plan(7).unwrap(),
            &r,
            |_| panic!("existing branch allocation"),
            |_| panic!("existing leaf allocation"),
        )
        .unwrap();
    let retained = ready.retained();
    let install = ready.install(&mut l).unwrap();
    r.check_actual(retained).unwrap();
    r.commit_replacing(0, 0).unwrap();
    install.apply(3);
    assert_eq!(b.charged(), inventory(&l));
}
#[test]
fn locator_layout_is_measured_and_pinned_on_native_and_i686() {
    let values = [
        size_of::<Locator>(),
        size_of::<Plan>(),
        size_of::<Prepared>(),
        size_of::<Install<'_>>(),
        size_of::<Cell>(),
        size_of::<Node>(),
    ];
    eprintln!(
        "retirement locator {}-bit [root, plan, ready, install, cell, node]: {values:?}",
        usize::BITS
    );
    #[cfg(target_pointer_width = "64")]
    assert_eq!(values, [520, 192, 232, 240, 56, 32]);
    #[cfg(target_pointer_width = "32")]
    assert_eq!(values, [260, 96, 116, 120, 28, 16]);
}

pub(crate) fn expected_backing(channel: u16, prior: &[u16]) -> usize {
    let branches = usize::from(!prior.iter().any(|c| c >> 12 == channel >> 12))
        + usize::from(!prior.iter().any(|c| c >> 8 == channel >> 8));
    let leaf = usize::from(!prior.iter().any(|c| c >> 4 == channel >> 4));
    branches * 16 * size_of::<Option<Node>>() + leaf * 16 * size_of::<Cell>()
}
