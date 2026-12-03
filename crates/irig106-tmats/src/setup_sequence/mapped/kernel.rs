//! Closed storage-independent join/witness and receipt mechanics. No policy fork.
use super::*;
pub(super) fn no_text<E: Mode>(
    state: JoinState,
    witnesses: &[Option<TransitionWitness<E>>; 3],
    preview: JoinPreview,
) -> Result<NoTextPlan, AdmissionError> {
    if preview.appends_text() {
        return Err(AdmissionError::InconsistentBuild);
    }
    let next = preview.state();
    let witness = if next == state {
        None
    } else {
        let changed = [
            state.first_stop().is_none() && next.first_stop().is_some(),
            state.first_unavailable().is_none() && next.first_unavailable().is_some(),
            !state.unavailable_join() && next.unavailable_join(),
        ];
        if !changed.contains(&true) {
            return Err(AdmissionError::InconsistentBuild);
        }
        Some((
            witnesses
                .iter()
                .inspect(|_| crate::work_counter::input(1))
                .position(Option::is_none)
                .ok_or(AdmissionError::InconsistentBuild)?,
            changed,
        ))
    };
    Ok(NoTextPlan {
        before: state,
        preview,
        witness,
    })
}
pub(super) fn witness<E: Mode>(
    witnesses: &mut [Option<TransitionWitness<E>>; 3],
    plan: NoTextPlan,
    payload: Option<E>,
    scope: Option<SetupJoinScope>,
    extent: usize,
    pairs: usize,
) {
    if let Some((index, changed)) = plan.witness {
        witnesses[index] = Some(TransitionWitness {
            receipt: Entry {
                receipt: Receipt {
                    event: plan.preview.event(),
                    scope,
                    before: extent,
                    after: extent,
                    pair_ordinal: None,
                },
                payload: payload.expect("validated prepaid payload"),
                summary: E::empty_summary(),
            },
            pair_count: pairs,
            changed,
        });
    }
}
pub(super) fn text_entry<E: Mode>(
    pending: E::Pending<'_>,
    mut summary: E::Summary,
    before: JoinState,
    after: JoinState,
    receipt: Receipt,
    packet: Option<CorePacketSource<'_>>,
) -> Entry<E> {
    E::record_summary(&mut summary, before, after, receipt.event, packet);
    Entry {
        receipt,
        payload: E::finish(pending),
        summary,
    }
}
