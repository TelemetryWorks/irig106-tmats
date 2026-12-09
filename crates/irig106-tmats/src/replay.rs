//! Private #290 byte-faithful replay. ADR-0002/0003/0010; L3-WRT-004–010.
//! Original setup TEXT only (106-24R1 Ch11 11.2.7.2 pp.11-50–51,
//! 11.2.1.4 p.11-11). No interpretation, repair, checksum exclusion or I/O
//! destination policy. The actual recording port accepts frozen R3c only.
use crate::checksum_domain::Source;
use crate::{BudgetExhausted, ManagedBudget};
use std::{
    io::{self, ErrorKind, Write},
    mem::size_of,
};

#[cfg(test)]
thread_local! {static QUERIES:std::cell::Cell<usize>=const{std::cell::Cell::new(0)};}
#[cfg(test)]
pub(crate) fn query_count() -> usize {
    QUERIES.with(std::cell::Cell::get)
}
#[inline]
fn query_step() {
    #[cfg(test)]
    QUERIES.with(|n| n.set(n.get() + 1));
}

#[derive(Debug)]
pub(crate) enum Admission {
    Budget(BudgetExhausted),
    Inconsistent,
}
/// A paid, source-independent single-operation control capacity. It retains no
/// cursor, source, output prefix, error or ledger borrow between calls.
pub(crate) struct Workspace {
    paid: usize,
}
#[derive(Default, Debug, Eq, PartialEq)]
pub(crate) struct Work {
    pub(crate) chunks: usize,
    pub(crate) bytes: usize,
    pub(crate) calls: usize,
    pub(crate) accepted: usize,
}
struct Flight<'a, S: Source + 'a> {
    _source: &'a S,
    cursor: S::Cursor<'a>,
    sink: &'a mut dyn Write,
    pending: &'a [u8],
}
impl Workspace {
    pub(crate) fn charge<S: Source>() -> usize {
        size_of::<Self>()
            + size_of::<S>()
            + size_of::<Flight<'_, S>>()
            + size_of::<Work>()
            + size_of::<io::Result<()>>()
            + size_of::<Admission>()
            + size_of::<crate::budget::BudgetReservation<'_>>()
    }
    pub(crate) fn admit<S: Source>(b: &mut ManagedBudget) -> Result<Self, Admission> {
        Self::admit_with::<S>(b, |paid| Self { paid })
    }
    fn admit_with<S: Source>(
        b: &mut ManagedBudget,
        factory: impl FnOnce(usize) -> Self,
    ) -> Result<Self, Admission> {
        let charge = Self::charge::<S>();
        let reservation = b.reserve(charge).map_err(Admission::Budget)?;
        let ready = factory(charge);
        if ready.paid != charge {
            return Err(Admission::Inconsistent);
        }
        reservation
            .check_actual(charge)
            .map_err(Admission::Budget)?;
        reservation
            .commit_replacing(charge, 0)
            .map_err(|e| match e {
                crate::budget::BudgetReplacementError::Budget(e) => Admission::Budget(e),
                _ => Admission::Inconsistent,
            })?;
        Ok(ready)
    }
}
/// Mechanical shared loop. Raw is a synthetic harness port, not a way to create
/// an R3c revision. The producer adapter passes the actual frozen Revision.
pub(crate) fn emit<S: Source>(
    source: &S,
    sink: &mut dyn Write,
    workspace: &mut Workspace,
    work: &mut Work,
) -> io::Result<()> {
    query_step();
    if workspace.paid != Workspace::charge::<S>() {
        return Err(ErrorKind::InvalidData.into());
    }
    let mut flight = Flight {
        _source: source,
        cursor: source.cursor(),
        sink,
        pending: &[],
    };
    for (_base, bytes) in flight.cursor.by_ref() {
        work.chunks += 1;
        work.bytes += bytes.len();
        // Empty contributors NEVER reach Write, where Ok(0) would be honest.
        if bytes.is_empty() {
            continue;
        }
        flight.pending = bytes;
        while !flight.pending.is_empty() {
            work.calls += 1;
            let n = flight.sink.write(flight.pending)?; // ALL errors, including Interrupted, return unchanged
            if n == 0 {
                return Err(ErrorKind::WriteZero.into());
            }
            if n > flight.pending.len() {
                return Err(ErrorKind::InvalidData.into());
            }
            work.accepted += n;
            flight.pending = &flight.pending[n..];
        }
    }
    Ok(()) // no flush and no post-completion probe
}
#[cfg(test)]
mod tests;
