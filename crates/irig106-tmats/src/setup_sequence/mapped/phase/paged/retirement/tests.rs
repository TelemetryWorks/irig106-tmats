use super::{locator::*, queues::*};
use crate::{
    budget::ManagedBudget,
    paged_slots::{PagedSlots, Work},
};
use std::mem::size_of;

pub(super) struct Driver {
    pub(super) map: Locator,
    pub(super) q: Queues,
    pub(super) store: PagedSlots<Links>,
    pub(super) budget: ManagedBudget,
}
fn controls() -> usize {
    size_of::<Locator>()
        + size_of::<Queues>()
        + size_of::<PagedSlots<Links>>()
        + size_of::<super::locator::Plan>()
        + size_of::<super::locator::Prepared>()
        + size_of::<super::locator::Install<'_>>()
        + size_of::<crate::paged_slots::Prepared<Links>>()
        + size_of::<Arm<'_, PagedSlots<Links>>>()
        + size_of::<Change<'_, PagedSlots<Links>>>()
        + size_of::<Transaction<'_, PagedSlots<Links>>>()
        + size_of::<Ready<'_, PagedSlots<Links>>>()
        + size_of::<Run>()
        + size_of::<super::queues::Cursor>()
}
impl Driver {
    pub(super) fn new() -> Self {
        let mut budget = ManagedBudget::new(1 << 28);
        budget
            .reserve(controls())
            .unwrap()
            .commit(controls())
            .unwrap();
        Self {
            map: Locator::new(),
            q: Queues::new(),
            store: PagedSlots::new(),
            budget,
        }
    }
    pub(super) fn retain_links(&mut self, c: u16) -> usize {
        let id = self.store.len();
        let mut w = Work::default();
        let p = self.store.plan_append(&mut w).unwrap();
        let r = self
            .budget
            .reserve(self.store.planned_backing(p, &mut w).unwrap())
            .unwrap();
        let ready = self.store.prepare(p, &r, &mut w).unwrap();
        ready.validate_receiver(&self.store, &mut w).unwrap();
        let retained = ready.retained_bytes();
        r.check_actual(retained).unwrap();
        r.commit_replacing(retained, 0).unwrap();
        ready.apply(&mut self.store, Links::empty(c), &mut w);
        id
    }
    pub(super) fn retain(&mut self, c: u16) -> usize {
        let id = self.store.len();
        let mut w = Work::default();
        let lp = self.map.plan(c).unwrap();
        let op = self.store.plan_append(&mut w).unwrap();
        let planned = lp.backing() + self.store.planned_backing(op, &mut w).unwrap();
        let r = self.budget.reserve(planned).unwrap();
        let path = self.map.prepare(lp, &r).unwrap();
        let owner = self.store.prepare(op, &r, &mut w).unwrap();
        let locator = path.retained();
        let path = path.install(&mut self.map).unwrap();
        owner.validate_receiver(&self.store, &mut w).unwrap();
        let retained = locator + owner.retained_bytes();
        r.check_actual(retained).unwrap();
        r.commit_replacing(retained, 0).unwrap();
        path.apply(id);
        owner.apply(&mut self.store, Links::empty(c), &mut w);
        id
    }
    pub(super) fn add(&mut self, c: u16, fresh: bool) -> usize {
        let id = self.retain(c);
        // Primitive-only driver: no producer authority is claimed. Integration
        // must fold all new arm proofs into its ONE aggregate transaction.
        let arm_before = crate::work_counter::page_count();
        let ready = self
            .q
            .arm(&mut self.map, &mut self.store, id, fresh)
            .unwrap();
        let r = self.budget.reserve(0).unwrap();
        r.commit_replacing(0, 0).unwrap();
        ready.apply();
        let l = usize::BITS as usize / 4 + 1;
        assert!(
            crate::work_counter::page_count() - arm_before <= 26 * (l + 1) + 8,
            "arming walked old pending links"
        );
        assert_eq!(
            controls() + self.map.heap_bytes() + self.store.heap_bytes(),
            self.budget.charged()
        );
        id
    }
    fn selected(&self, kind: Selection) -> Vec<usize> {
        let run = self.q.select(&self.map, &self.store, kind).unwrap();
        let mut cursor = run.cursor();
        let mut ids = Vec::new();
        while let Some(id) = cursor.next(&self.store).unwrap() {
            ids.push(id);
        }
        assert_eq!(ids.len(), run.len());
        ids
    }
    fn apply(&mut self, kind: Selection) {
        let run = self.q.select(&self.map, &self.store, kind).unwrap();
        let ready = self.q.change(&mut self.map, &mut self.store, run).unwrap();
        let r = self.budget.reserve(0).unwrap();
        r.commit_replacing(0, 0).unwrap();
        ready.apply();
    }
    pub(super) fn snapshot(&self) -> String {
        format!(
            "{:?} {:?} {:?} {} {}",
            self.map,
            self.q,
            (0..self.store.len())
                .map(|i| self.store.get(i).unwrap())
                .collect::<Vec<_>>(),
            self.budget.charged(),
            self.store.heap_bytes()
        )
    }
    fn inventory(&self) -> usize {
        // Directory recursion is a reporting/oracle-only walk, never a dispatch.
        // Locator tests independently inventory the capacities of every page.
        controls()
            + super::locator::tests::heap_inventory(&self.map)
            + crate::paged_slots::tests::inventory(&self.store)
            - size_of::<PagedSlots<Links>>()
    }
}
fn measured(d: &mut Driver, kind: Selection, changed: usize) -> usize {
    let before = crate::work_counter::page_count();
    let run = d.q.select(&d.map, &d.store, kind).unwrap();
    assert_eq!(run.len(), changed); // expected by the independent test model
    // Enumeration is inside the measured window (no hidden return walk).
    let mut cursor = run.cursor();
    let mut returned = 0;
    while cursor.next(&d.store).unwrap().is_some() {
        returned += 1;
    }
    assert_eq!(returned, changed);
    let ready =
        d.q.transaction(&mut d.map, &mut d.store, Some(run), None)
            .seal()
            .unwrap();
    let token = d.budget.reserve(0).unwrap();
    token.commit_replacing(0, 0).unwrap();
    ready.apply();
    let work = crate::work_counter::page_count() - before;
    // Per changed item: enum 1 read; validate cursor+own+three neighbor pairs
    // <=11 reads; apply <=17 reads/writes and <=9 fixed link/directory steps.
    // A paged lookup costs <= L+1. Root/select/empty-cursor costs <= 12.
    let l = usize::BITS as usize / 4 + 1;
    let bound = 12 + changed * (29 * (l + 1) + 16);
    assert!(
        work <= bound,
        "{kind:?}: work {work} > {bound}, changed {changed}"
    );
    assert_eq!(d.budget.charged(), d.inventory());
    work
}
#[test]
fn static_4096_links_and_65536_deliveries_have_q_independent_work() {
    let mut d = Driver::new();
    for c in 0..4096 {
        d.add(c, true);
    }
    assert_eq!(d.q.len(), 4096);
    measured(&mut d, Selection::Unknown, 4096);
    let mut maximum = 0;
    for i in 0..65536 {
        let selection = if i % 2 == 0 {
            Selection::Channel(65535)
        } else {
            Selection::Unknown
        };
        maximum = maximum.max(measured(&mut d, selection, 0));
        assert_eq!(d.q.len(), 4096);
    }
    assert!(maximum <= 12);
    // New arms alone become fresh, even among many previously uncertain links.
    for _ in 0..3 {
        d.add(7, true);
    }
    measured(&mut d, Selection::Unknown, 3);
    measured(&mut d, Selection::Unknown, 0); // no deferred cleanup/output clear
    measured(&mut d, Selection::Channel(7), 4); // old + ALL new channel-7 links
    measured(&mut d, Selection::Channel(7), 0);
    measured(&mut d, Selection::Terminal, 4095);
    measured(&mut d, Selection::Unknown, 0);
    measured(&mut d, Selection::Terminal, 0);
    assert_eq!(d.q.len(), 0);
}
#[test]
fn independent_membership_oracle_covers_all_short_selection_traces() {
    // Model membership as simple sets, without intrusive links, page traversal
    // or implementation cursor/list helpers. It is outside counted windows.
    #[derive(Clone)]
    struct Expected {
        c: u16,
        pending: bool,
        fresh: bool,
    }
    for encoding in 0usize..6usize.pow(5) {
        let mut d = Driver::new();
        let mut expected = Vec::<Expected>::new();
        let mut word = encoding;
        for _ in 0..5 {
            let action = word % 6;
            word /= 6;
            match action {
                0..=2 => {
                    let c = action as u16 % 2;
                    let fresh = action != 2;
                    d.add(c, fresh);
                    expected.push(Expected {
                        c,
                        pending: true,
                        fresh,
                    });
                }
                _ => {
                    let kind = match action {
                        3 => Selection::Channel(0),
                        4 => Selection::Unknown,
                        _ => Selection::Terminal,
                    };
                    let ids: Vec<_> = expected
                        .iter()
                        .enumerate()
                        .filter(|(_, e)| {
                            e.pending
                                && match kind {
                                    Selection::Channel(c) => c == e.c,
                                    Selection::Unknown => e.fresh,
                                    Selection::Terminal => true,
                                }
                        })
                        .map(|(i, _)| i)
                        .collect();
                    assert_eq!(d.selected(kind), ids);
                    // A dropped checked loan neither publishes nor holds credit.
                    let before = d.snapshot();
                    let run = d.q.select(&d.map, &d.store, kind).unwrap();
                    {
                        let _uncommitted = d.q.change(&mut d.map, &mut d.store, run).unwrap();
                    }
                    assert_eq!(d.snapshot(), before);
                    measured(&mut d, kind, ids.len());
                    for id in ids {
                        expected[id].fresh = false;
                        if kind != Selection::Unknown {
                            expected[id].pending = false;
                        }
                    }
                }
            }
            for kind in [
                Selection::Channel(0),
                Selection::Channel(1),
                Selection::Unknown,
                Selection::Terminal,
            ] {
                let want: Vec<_> = expected
                    .iter()
                    .enumerate()
                    .filter(|(_, e)| {
                        e.pending
                            && match kind {
                                Selection::Channel(c) => c == e.c,
                                Selection::Unknown => e.fresh,
                                Selection::Terminal => true,
                            }
                    })
                    .map(|(i, _)| i)
                    .collect();
                assert_eq!(d.selected(kind), want, "encoding {encoding}");
            }
            assert_eq!(d.q.len(), expected.iter().filter(|e| e.pending).count());
        }
    }
}
#[test]
fn multiple_links_per_channel_newest_locator_and_unknown_before_arm_are_preserved() {
    let mut d = Driver::new();
    d.add(7, true);
    d.add(7, false);
    d.add(8, true);
    assert_eq!(d.map.cell(7).unwrap().unwrap().newest, Some(1));
    assert_eq!(d.selected(Selection::Channel(7)), vec![0, 1]);
    assert_eq!(d.selected(Selection::Unknown), vec![0, 2]);
    d.apply(Selection::Unknown);
    assert!(d.selected(Selection::Unknown).is_empty());
    assert_eq!(d.selected(Selection::Channel(7)), vec![0, 1]);
    d.apply(Selection::Channel(7));
    assert_eq!(d.map.cell(7).unwrap().unwrap().newest, Some(1)); // resolve never changes routing
    assert_eq!(d.selected(Selection::Terminal), vec![2]);
    d.add(7, true);
    assert_eq!(d.map.cell(7).unwrap().unwrap().newest, Some(3));
    assert_eq!(d.selected(Selection::Channel(7)), vec![3]);
    assert_eq!(d.selected(Selection::Unknown), vec![3]);
}
#[test]
fn changed_loan_abort_and_unwind_leave_topology_and_ledger_exact() {
    let mut d = Driver::new();
    for i in 0..40 {
        d.add(i % 3, true);
    }
    let before = d.snapshot();
    let charged = d.budget.charged();
    for kind in [
        Selection::Unknown,
        Selection::Channel(1),
        Selection::Terminal,
    ] {
        let run = d.q.select(&d.map, &d.store, kind).unwrap();
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _loan = d.q.change(&mut d.map, &mut d.store, run).unwrap();
            panic!("last target before commit");
        }));
        assert!(result.is_err());
        assert_eq!(d.snapshot(), before);
        assert_eq!(d.budget.charged(), charged);
    }
    d.budget.try_set_limit(charged).unwrap();
    measured(&mut d, Selection::Terminal, 40);
    assert_eq!(d.budget.charged(), charged); // no refund of retained/resolved links
}
#[test]
fn stale_runs_and_rearming_resolved_ids_refuse_without_mutation() {
    let mut d = Driver::new();
    d.add(7, true);
    let stale = d.q.select(&d.map, &d.store, Selection::Unknown).unwrap();
    d.apply(Selection::Unknown);
    let before = d.snapshot();
    assert!(matches!(
        d.q.change(&mut d.map, &mut d.store, stale),
        Err(crate::paged_slots::Error::Inconsistent)
    ));
    assert_eq!(d.snapshot(), before);
    d.apply(Selection::Terminal);
    let before = d.snapshot();
    assert!(matches!(
        d.q.arm(&mut d.map, &mut d.store, 0, true),
        Err(crate::paged_slots::Error::Inconsistent)
    ));
    assert_eq!(d.snapshot(), before);
}
#[test]
fn queue_controls_and_inline_links_have_pinned_native_i686_layouts() {
    let values = [
        size_of::<Queues>(),
        size_of::<Links>(),
        size_of::<Run>(),
        size_of::<super::queues::Cursor>(),
        size_of::<Arm<'_, PagedSlots<Links>>>(),
        size_of::<Change<'_, PagedSlots<Links>>>(),
    ];
    eprintln!(
        "retirement Q {}-bit [root, links, run, cursor, arm, change]: {values:?}; driver controls={}",
        usize::BITS,
        controls()
    );
    #[cfg(target_pointer_width = "64")]
    assert_eq!(values, [96, 128, 72, 112, 40, 96]);
    #[cfg(target_pointer_width = "32")]
    assert_eq!(values, [48, 64, 36, 56, 20, 48]);
}

#[test]
fn foreign_equal_runs_and_stores_refuse_and_unselected_output_is_never_replayed() {
    let mut a = Driver::new();
    let mut b = Driver::new();
    a.add(7, true);
    b.add(7, true);
    let run = a.q.select(&a.map, &a.store, Selection::Channel(7)).unwrap();
    let before = b.snapshot();
    assert!(b.q.change(&mut b.map, &mut b.store, run).is_err());
    assert_eq!(b.snapshot(), before);
    assert!(run.cursor().next(&b.store).is_err());
    // Old result enumeration is explicit through its immutable run and source
    // borrow; the next selection has its own root. No previous output clearing.
    a.apply(Selection::Channel(7));
    assert!(a.selected(Selection::Terminal).is_empty());
}

#[test]
fn actual_exclusive_queue_loan_shape_has_positive_and_targeted_compile_fail_controls() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let dir = std::env::temp_dir().join(format!("tmats-retirement-loan-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("paged_slots")).unwrap();
    std::fs::create_dir_all(dir.join("retirement")).unwrap();
    struct Cleanup(std::path::PathBuf);
    impl Drop for Cleanup {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let _cleanup = Cleanup(dir.clone());
    // REAL modules copied unchanged, like the #272 split-loan harness. The
    // unused token alone is stubbed; no public library/test hook is introduced.
    std::fs::copy(root.join("paged_slots.rs"), dir.join("paged_slots/mod.rs")).unwrap();
    for name in ["batch.rs", "split.rs"] {
        std::fs::copy(
            root.join("paged_slots").join(name),
            dir.join("paged_slots").join(name),
        )
        .unwrap();
    }
    std::fs::copy(root.join("work_counter.rs"), dir.join("work_counter.rs")).unwrap();
    let source = root.join("setup_sequence/mapped/phase/paged/retirement");
    for name in ["locator.rs", "queues.rs"] {
        std::fs::copy(source.join(name), dir.join("retirement").join(name)).unwrap();
    }
    let prelude = "#![forbid(unsafe_code)]\n#![allow(dead_code)]\nmod budget { pub struct BudgetReservation<'a>(pub &'a ()); }\nmod paged_slots; mod work_counter; mod retirement; fn main() { retirement::exercise(); }";
    let setup = "let mut q=Queues::new(); let mut map=Locator::new(); let mut store=PagedSlots::<Links>::new(); let run=q.select(&map,&store,Selection::Unknown).unwrap(); let loan=q.transaction(&mut map,&mut store,Some(run),None).seal().unwrap();";
    let install_setup = "let mut map=Locator::new(); let plan=map.plan(7).unwrap(); let token=crate::budget::BudgetReservation(&()); let ready=map.prepare(plan,&token).unwrap(); let mut q=Queues::new(); let mut store=PagedSlots::<Links>::new(); let loan=q.transaction(&mut map,&mut store,None,Some((ready,0))).seal().unwrap();";
    let unavailable_setup = "let mut q=Queues::new(); let mut map=Locator::new(); let mut store=PagedSlots::<Links>::new();";
    let composed_setup = "let mut q=Queues::new(); let mut map=Locator::new(); let mut store=PagedSlots::<Links>::new(); let token=crate::budget::BudgetReservation(&()); let path=map.prepare(map.plan(7).unwrap(),&token).unwrap(); let run=q.select(&map,&store,Selection::Channel(9)).unwrap(); let mut tx=q.transaction(&mut map,&mut store,Some(run),Some((path,1))); tx.arm(0,true).unwrap(); tx.arm(1,true).unwrap(); let loan=tx.seal().unwrap();";
    for (name, body, code) in [
        (
            "pass",
            "drop(loan); let _=q.select(&map,&store,Selection::Unknown);",
            None,
        ),
        (
            "forget",
            "std::mem::forget(loan); let _=q.select(&map,&store,Selection::Unknown);",
            None,
        ),
        ("install_pass", "loan.apply(); let _=map.cell(7);", None),
        (
            "install_root",
            "map=Locator::new(); loan.apply();",
            Some("E0506"),
        ),
        (
            "old_arm_unavailable",
            "let _=q.arm(&mut map,&mut store,0,true);",
            Some("E0599"),
        ),
        (
            "old_change_unavailable",
            "let run=q.select(&map,&store,Selection::Unknown).unwrap(); let _=q.change(&mut map,&mut store,run);",
            Some("E0599"),
        ),
        (
            "old_install_unavailable",
            "let token=crate::budget::BudgetReservation(&()); let p=map.prepare(map.plan(7).unwrap(),&token).unwrap(); let _=p.install(&mut map);",
            Some("E0599"),
        ),
        (
            "raw_channel_unavailable",
            "let _=map.channel(7);",
            Some("E0061"),
        ),
        (
            "raw_apply_unavailable",
            "let token=crate::budget::BudgetReservation(&()); let p=map.prepare(map.plan(7).unwrap(),&token).unwrap(); p.apply_validated(&mut map,0);",
            Some("E0061"),
        ),
        (
            "publication_token_private",
            "let _=queues::Publication(());",
            Some("E0603"),
        ),
        (
            "raw_store_write_unavailable",
            "store.write(0, Links::empty(7));",
            Some("E0061"),
        ),
        (
            "raw_identity_override_unavailable",
            "struct Forged; impl Store for Forged { fn links(&self,_:usize)->Result<Links,crate::paged_slots::Error>{Ok(Links::empty(7))} fn write(&mut self,_:usize,_:Links,_:Publication){} fn identity(&self)->*const(){std::ptr::null()} }",
            Some("E0407"),
        ),
        (
            "raw_unregistered_adapter_unavailable",
            "struct Forged; impl Store for Forged { fn links(&self,_:usize)->Result<Links,crate::paged_slots::Error>{Ok(Links::empty(7))} fn write(&mut self,_:usize,_:Links,_:Publication){} }",
            Some("E0277"),
        ),
        (
            "external_identity_seal_private",
            "fn outside_registration_boundary() { struct Forged; impl crate::retirement::queues::sealed::Identity for Forged { fn identity(&self)->*const(){std::ptr::null()} } }",
            Some("E0603"),
        ),
        ("composed_pass", "loan.apply();", None),
        (
            "composed_root",
            "q=Queues::new(); loan.apply();",
            Some("E0506"),
        ),
        (
            "composed_map",
            "map=Locator::new(); loan.apply();",
            Some("E0506"),
        ),
        (
            "composed_store",
            "drop(store); loan.apply();",
            Some("E0505"),
        ),
        (
            "composed_alias",
            "let _other=q.transaction(&mut map,&mut store,None,None); loan.apply();",
            Some("E0499"),
        ),
        ("root", "q=Queues::new(); loan.apply();", Some("E0506")),
        (
            "locator",
            "map=Locator::new(); loan.apply();",
            Some("E0506"),
        ),
        ("store", "drop(store); loan.apply();", Some("E0505")),
        (
            "alias",
            "let _other=q.transaction(&mut map,&mut store,Some(run),None); loan.apply();",
            Some("E0499"),
        ),
    ] {
        let setup = if name.starts_with("old_")
            || name.starts_with("raw_")
            || name == "publication_token_private"
        {
            unavailable_setup
        } else if name.starts_with("composed_") {
            composed_setup
        } else if name.starts_with("install_") {
            install_setup
        } else {
            setup
        };
        let external = name.starts_with("external_");
        let inside_body = if external { "" } else { body };
        std::fs::write(dir.join("retirement/mod.rs"), format!("mod locator; mod queues; use locator::*; use queues::*; use crate::paged_slots::PagedSlots; pub(crate) fn exercise() {{ {setup} {inside_body} }}")).unwrap();
        let file = dir.join(format!("{name}.rs"));
        std::fs::write(
            &file,
            format!("{prelude}\n{}", if external { body } else { "" }),
        )
        .unwrap();
        let compiler = std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
        let out = std::process::Command::new(compiler)
            .args(["--edition=2024", "--emit=metadata", "--crate-type=bin"])
            .arg(&file)
            .arg("--out-dir")
            .arg(&dir)
            .output()
            .unwrap();
        let diagnostic = String::from_utf8_lossy(&out.stderr);
        match code {
            None => assert!(out.status.success(), "{name}: {diagnostic}"),
            Some(code) => {
                assert!(!out.status.success(), "{name} compiled");
                assert!(diagnostic.contains(code), "{name}: {diagnostic}");
            }
        }
    }
}

#[test]
fn change_install_and_multiple_arms_publish_under_one_commit() {
    let mut d = Driver::new();
    // #275's storage sequence: ch7 seq0/seq2 create owners 0/1; the ch9
    // marker arms both, with no self-resolution. This is a topology fixture,
    // not a replacement for the future real-reader/phase integration oracle.
    let first = d.retain(7);
    let second = d.retain(7);
    assert_eq!((first, second), (0, 1));
    let run = d.q.select(&d.map, &d.store, Selection::Channel(9)).unwrap();
    let r = d.budget.reserve(0).unwrap();
    let mut tx = d.q.transaction(&mut d.map, &mut d.store, Some(run), None);
    tx.arm(first, true).unwrap();
    tx.arm(second, true).unwrap();
    let ready = tx.seal().unwrap();
    r.commit_replacing(0, 0).unwrap();
    ready.apply();
    assert_eq!(d.selected(Selection::Channel(7)), vec![0, 1]);
    // ch7 seq3 resolves both old links and updates newest to owner2 in ONE
    // commit. No install validation is attempted after pending was removed.
    let third = d.retain_links(7);
    assert_eq!(d.map.cell(7).unwrap().unwrap().newest, Some(1));
    let run = d.q.select(&d.map, &d.store, Selection::Channel(7)).unwrap();
    let p = d.map.plan(7).unwrap();
    let r = d.budget.reserve(p.backing()).unwrap();
    let path = d.map.prepare(p, &r).unwrap();
    let tx =
        d.q.transaction(&mut d.map, &mut d.store, Some(run), Some((path, third)));
    r.check_actual(tx.retained()).unwrap();
    let ready = tx.seal().unwrap();
    r.commit_replacing(0, 0).unwrap();
    ready.apply();
    assert_eq!(d.q.len(), 0);
    assert_eq!(d.map.cell(7).unwrap().unwrap().newest, Some(2));
    assert_eq!(d.budget.charged(), d.inventory());
    // Existing channel9 pending resolves WHILE the marker arms two new
    // channel7 owners. All three parts, including a missing locator path,
    // can share one loan across the enclosing commit.
    let older = d.add(9, true);
    let a = d.retain_links(0xabcd);
    let b = d.retain_links(0xabcd);
    let run = d.q.select(&d.map, &d.store, Selection::Channel(9)).unwrap();
    assert_eq!(run.len(), 1);
    let p = d.map.plan(0xabcd).unwrap();
    let r = d.budget.reserve(p.backing()).unwrap();
    let path = d.map.prepare(p, &r).unwrap();
    let mut tx =
        d.q.transaction(&mut d.map, &mut d.store, Some(run), Some((path, b)));
    tx.arm(a, true).unwrap();
    tx.arm(b, false).unwrap();
    let retained = tx.retained();
    r.check_actual(retained).unwrap();
    let ready = tx.seal().unwrap();
    r.commit_replacing(retained, 0).unwrap();
    ready.apply();
    assert_eq!(d.selected(Selection::Channel(9)), Vec::<usize>::new());
    assert_eq!(d.selected(Selection::Channel(0xabcd)), vec![a, b]);
    assert_eq!(d.selected(Selection::Unknown), vec![a]);
    assert_eq!(d.map.cell(9).unwrap().unwrap().newest, Some(older));
    assert_eq!(d.map.cell(0xabcd).unwrap().unwrap().newest, Some(b));
    assert_eq!(d.budget.charged(), d.inventory());
}

#[test]
fn composed_abort_last_arm_failure_and_unwind_clear_all_scratch() {
    let mut d = Driver::new();
    d.add(9, true);
    let a = d.retain(7);
    let b = d.retain(7);
    let before = d.snapshot();
    for unwind in [false, true] {
        let run = d.q.select(&d.map, &d.store, Selection::Channel(9)).unwrap();
        let r = d.budget.reserve(0).unwrap();
        let path = d.map.prepare(d.map.plan(7).unwrap(), &r).unwrap();
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut tx =
                d.q.transaction(&mut d.map, &mut d.store, Some(run), Some((path, b)));
            tx.arm(a, true).unwrap();
            tx.arm(b, true).unwrap();
            if unwind {
                panic!("last target before commit");
            }
            assert!(tx.arm(a, true).is_err());
            // Dropping a sealed composition is also an atomic abort.
            let _ready = tx.seal().unwrap();
        }));
        assert_eq!(result.is_err(), unwind);
        drop(r);
        assert_eq!(d.snapshot(), before);
    }
}

#[test]
fn composed_arms_are_bounded_without_a_pending_or_archive_term() {
    let mut d = Driver::new();
    for c in 0..4096 {
        d.add(c, true);
    }
    let ids: Vec<_> = (0..32).map(|_| d.retain(7)).collect();
    let old = crate::work_counter::page_count();
    let run =
        d.q.select(&d.map, &d.store, Selection::Channel(65535))
            .unwrap();
    let r = d.budget.reserve(0).unwrap();
    let mut tx = d.q.transaction(&mut d.map, &mut d.store, Some(run), None);
    for &id in &ids {
        tx.arm(id, true).unwrap();
    }
    let ready = tx.seal().unwrap();
    r.commit_replacing(0, 0).unwrap();
    ready.apply();
    let l = usize::BITS as usize / 4 + 1;
    // push: <=7 lookups; seal: <=5; apply: <=16. Fixed channel/tail
    // metadata and scratch are <=14 counted steps per arm. No Q subtotal.
    let bound = 12 + ids.len() * (28 * (l + 1) + 14);
    let work = crate::work_counter::page_count() - old;
    assert!(work <= bound, "composed arms {work}/{bound}");
    assert_eq!(d.q.len(), 4096 + ids.len());
    assert_eq!(d.budget.charged(), d.inventory());
}

#[test]
fn composed_loan_and_inline_scratch_layouts_are_measured_on_both_targets() {
    let layout = [
        size_of::<Transaction<'_, PagedSlots<Links>>>(),
        size_of::<Ready<'_, PagedSlots<Links>>>(),
        size_of::<Links>(),
    ];
    eprintln!(
        "composed retirement {}-bit [builder, ready, links]={layout:?}; controls={}",
        usize::BITS,
        controls()
    );
    #[cfg(target_pointer_width = "64")]
    assert_eq!(layout, [376, 376, 128]);
    #[cfg(target_pointer_width = "32")]
    assert_eq!(layout, [188, 188, 64]);
}

#[test]
fn composed_final_run_and_install_validation_refuse_and_clear_staged_arms() {
    for foreign_install in [false, true] {
        let mut d = Driver::new();
        d.add(9, true);
        let id = d.retain(7);
        let mut foreign = Driver::new();
        foreign.add(9, true);
        let run = if foreign_install {
            d.q.select(&d.map, &d.store, Selection::Channel(9)).unwrap()
        } else {
            foreign
                .q
                .select(&foreign.map, &foreign.store, Selection::Channel(9))
                .unwrap()
        };
        let before = d.snapshot();
        let charged = d.budget.charged();
        let p = foreign.map.plan(7).unwrap();
        let r = d.budget.reserve(p.backing()).unwrap();
        let path = if foreign_install {
            Some((foreign.map.prepare(p, &r).unwrap(), id))
        } else {
            None
        };
        let mut tx = d.q.transaction(&mut d.map, &mut d.store, Some(run), path);
        tx.arm(id, true).unwrap();
        assert!(tx.seal().is_err());
        drop(r);
        assert_eq!(d.snapshot(), before);
        assert_eq!(d.budget.charged(), charged);
    }
}
