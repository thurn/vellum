//! The counters that a permanent enters with because the permanent it copies has them
//! ([`Rewrite::EnterAsCopyWithCopiedCounters`](vellum_card::Rewrite::EnterAsCopyWithCopiedCounters)).
//! A permanent may have counters of any number of kinds, more than an [`Entry`] has places for, so
//! those of the first kinds are in the entry and the rest wait in [`Sink::copied_counters`].
//!
//! Implements: none. Keeps the counters of a replacement whose rules the parent module applies.

use vellum_kernel::reference::Permanent;

use super::super::Move;
use crate::fixed::Full;
use crate::layout::{Layout, Number as _};
use crate::replacement::event::{Entry, Sink};
use crate::state::{CounterKind, ObjectRef, State};

/// The most kinds of copied counters an entry holds. The other places are for the counters that
/// other effects give and for the permanent's own.
const IN_ENTRY: usize = 2;

/// Has the object of `proposal` enter with the counters now on the permanent in `copied`, as many
/// of each kind. +1/+1 counters come first, so they are in the entry, since the filters of other
/// replacement effects may ask the power it would have. Lore counters never are: a Saga's own wait
/// in [`Entry::saga_lore`], to which [`merge`] adds them.
#[cold]
#[inline(never)]
pub(super) fn give<L: Layout>(
    s: &State<L>,
    sink: &mut Sink<L>,
    proposal: &mut Move<L>,
    copied: L::Slot,
) -> Result<(), Full> {
    let slot = proposal.slot;
    sink.copied_counters.retain(|&(copier, ..)| copier != slot);
    let mut in_entry = 0;
    let plus_one = |kind| kind == CounterKind::PlusOne;
    let counters = s.counters(copied);
    let first = counters.iter().filter(|&(kind, _)| plus_one(kind));
    let rest = counters.iter().filter(|&(kind, _)| !plus_one(kind));
    for (kind, n) in first.chain(rest) {
        if in_entry < IN_ENTRY && kind != CounterKind::Lore {
            in_entry += 1;
            proposal.entry.enters_with(kind, n)?;
        } else {
            sink.copied_counters.push((slot, kind, n));
        }
    }
    Ok(())
}

/// Takes the counters waiting for the object in `slot` out of the sink. Those of a kind that
/// `entry` has too join the entry's, because the counters of a kind are one sum to the effects that
/// change how many a permanent enters with. Returns the others.
#[cold]
#[inline(never)]
pub(super) fn merge<L: Layout>(
    sink: &mut Sink<L>,
    slot: L::Slot,
    entry: &mut Entry<L>,
) -> Result<Vec<(CounterKind, L::Count)>, Full> {
    let mut others = Vec::new();
    for (_, kind, n) in (sink.copied_counters).extract_if(.., |&mut (copier, ..)| copier == slot) {
        let place = if kind == CounterKind::Lore {
            Some(&mut entry.saga_lore).filter(|lore| !lore.is_zero())
        } else {
            std::iter::once(&mut entry.counters)
                .chain(&mut entry.additional)
                .flatten()
                .find(|(other, _)| *other == kind)
                .map(|(_, have)| have)
        };
        if let Some(have) = place {
            *have = have.checked_add(n).ok_or_else(Full::here)?;
        } else {
            others.push((kind, n));
        }
    }
    Ok(others)
}

/// Puts the counters waiting for `permanent`, which just arrived as a copy, on it.
#[cold]
#[inline(never)]
pub(in crate::replacement) fn put_waiting<L: Layout>(
    s: &mut State<L>,
    sink: &mut Sink<L>,
    permanent: Permanent<L>,
) -> Result<(), Full> {
    let slot = permanent.slot();
    for (_, kind, n) in (sink.copied_counters).extract_if(.., |&mut (copier, ..)| copier == slot) {
        let object = s.current(ObjectRef::from(permanent)).expect("just arrived");
        let _ = s.add_counters(object, kind, n, false)?;
    }
    Ok(())
}
