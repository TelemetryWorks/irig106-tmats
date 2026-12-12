use crate::setup_sequence::mapped::producer_port::Read as _;
// Appended ONLY in the copied source; never an API or production hook.
macro_rules! assert_eq {
 ($a:expr,$b:expr $(,)?)=>{std::assert_eq!($a,$b,"PolicyFailure: measurement oracle")};
 ($a:expr,$b:expr,$($args:tt)+)=>{std::assert_eq!($a,$b,"PolicyFailure: {}",format_args!($($args)+))};
}
macro_rules! assert {
 ($cond:expr $(,)?)=>{std::assert!($cond,"PolicyFailure: measurement oracle")};
 ($cond:expr,$($args:tt)+)=>{std::assert!($cond,"PolicyFailure: {}",format_args!($($args)+))};
}
pub(crate) fn measurement_inventory(h: &Host<'_>) -> usize {
    super::tests::inventory(&h.inner) + h.extra
}
#[allow(clippy::too_many_arguments)]
pub(crate) fn measurement_work(
    h: &Host<'_>,
    m: usize,
    a: usize,
    r: usize,
    k: usize,
    f: usize,
    new: bool,
    old: (usize, usize, usize, usize, (usize, usize, usize), usize),
) {
    let aux = measure_gate::phase_count() - old.5;
    assert!(aux <= 20 * (a + r + 3), "phase D1 {aux}");
    assert!(
        aux >= usize::from(a + r > 0),
        "PolicyFailure: phase counter lower bound"
    );
    let raw = crate::work_counter::raw_count() - old.0;
    let pages = crate::work_counter::page_count() - old.1;
    let catalog = crate::work_counter::catalog_count() - old.2;
    let freeze = crate::work_counter::freeze_count() - old.3;
    let assessment = crate::work_counter::assessment_counts();
    let l = usize::BITS as usize / 4 + 1;
    // Source dimensions from the independent wire recipe; multi-span count is
    // conservatively ceil(packet/BLOCK_BYTES)+1, never from measured work.
    let d = (m + 28).div_ceil(irig106_core::BLOCK_BYTES) + 1;
    assert!(
        raw <= super::raw_bound(m, d, d, a + r + 1, 1, new),
        "raw D1 {raw}"
    );
    let bound = super::tests::catalog_bound(r, k, new);
    assert!(
        catalog <= bound,
        "catalog D1 {catalog} > {bound}, r={r},k={k}"
    );
    assert!(
        pages
            <= super::page_bound(m / 4 + 1, a + r + 1, m > 0 || new, new)
                + (12 * l + 20) * a
                + bound,
        "page D1 {pages}"
    );
    assert_eq!(freeze, 26 * f, "independent freeze count");
    let changed = assessment.2 - old.4.2;
    assert_eq!(
        assessment.1 - old.4.1,
        3 * changed,
        "isolated changed-only assessment work"
    );
    assert!(changed <= a + r + usize::from(new) + 1);
    assert!(assessment.0 - old.4.0 <= 12 * (a + r + usize::from(new) + 1));
    assert!(h.inner.catalog.pending() <= h.inner.owner_count());
}
// Independent current-fact key: no proposed assessment key, version or plan length.
fn fact(o: &super::Owner) -> (u32, u8, u8) {
    let j = o.mapped.state();
    (
        o.phase.mask,
        u8::from(j.first_stop().is_some())
            | (u8::from(j.first_unavailable().is_some()) << 1)
            | (u8::from(j.unavailable_join()) << 2),
        o.phase.recent.map_or(0, |r| {
            u8::from(r.join.first_unavailable().is_some()) | (u8::from(r.resolution.is_some()) << 1)
        }),
    )
}
pub(crate) struct MeasurementBefore(Vec<(usize, (u32, u8, u8), bool, usize)>);
pub(crate) fn measurement_before(
    h: &Host<'_>,
    ch: u16,
    terminal: bool,
    r: usize,
) -> MeasurementBefore {
    let p = &h.inner;
    let mut ids: Vec<_> = p
        .index
        .iter(&mut super::PageWork::default())
        .map(|k| k.expect("PolicyFailure: owner").owner())
        .collect();
    if let Some(s) = p.recipient.destination() {
        if !ids.contains(&s.owner) {
            ids.push(s.owner)
        }
    }
    // Only heavy changes scan the independent phase relations, OUTSIDE the window.
    // Zero-change static Q never scans the archive, even in the oracle.
    if r > 0 {
        for id in 0..p.owner_count() {
            let o = get(&p.owners, id).expect("PolicyFailure: owner");
            if o.phase.recent.is_some_and(|q| q.resolution.is_none())
                && (terminal || o.mapped.state().channel() == ch)
                && !ids.contains(&id)
            {
                ids.push(id)
            }
        }
    }
    MeasurementBefore(
        ids.into_iter()
            .map(|id| {
                let o = get(&p.owners, id).expect("PolicyFailure: owner");
                (
                    id,
                    fact(o),
                    o.mapped.frozen().is_some(),
                    o.assessments.len(),
                )
            })
            .collect(),
    )
}
pub(crate) fn measurement_versions(
    h: &Host<'_>,
    before: MeasurementBefore,
    old: (usize, usize, usize),
) {
    let mut changed = 0;
    for (id, key, frozen, n) in before.0 {
        let o = get(&h.inner.owners, id).expect("PolicyFailure: owner");
        let now_frozen = o.mapped.frozen().is_some();
        let update = now_frozen && (!frozen || fact(o) != key);
        changed += usize::from(update);
        assert_eq!(o.assessments.len(), n + usize::from(update));
    }
    let now = crate::work_counter::assessment_counts();
    assert_eq!(
        now.1 - old.1,
        3 * changed,
        "independent changed-fact snapshot subtotal"
    );
    assert_eq!(now.2 - old.2, changed);
}
