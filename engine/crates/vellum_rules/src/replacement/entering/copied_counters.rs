//! The counters of any number of kinds that a permanent enters with: those of the permanent it copies
//! ([`Rewrite::EnterAsCopyWithCopiedCounters`](vellum_card::Rewrite::EnterAsCopyWithCopiedCounters)),
//! one of each kind on another permanent
//! ([`Rewrite::WithEachCounterKindOn`](vellum_card::Rewrite::WithEachCounterKindOn)), and those for the
//! keywords of cards it discards
//! ([`EntryAction::DiscardForCounters`](vellum_card::EntryAction::DiscardForCounters)), and those
//! noted as it was exiled ([`Bring::ReturnNoted`](vellum_card::Bring::ReturnNoted)). They may be of
//! more kinds than an [`Entry`] has places for, so those of the first kinds are in the entry and the
//! rest wait in [`Sink::copied_counters`].
//!
//! Implements: none. Keeps the counters of a replacement whose rules the parent module applies.

use super::super::Move;
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::layout::{Layout, Number as _};
use crate::replacement::event::{Entry, Sink};
use crate::state::{CounterKind, ObjectRef, State};

/// The most kinds of these counters an entry holds. The other places are for the counters that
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
    forget(sink, slot);
    for (kind, n) in in_order(s, copied) {
        add_from(sink, slot, &mut proposal.entry, (kind, n), true)?;
    }
    Ok(())
}

/// Takes back the counters of a copy that wait for the object in `slot`, for a choice of copy made
/// again. Those it enters with whatever it copies, such as the ones noted as it was exiled, stay.
pub(super) fn forget<L: Layout>(sink: &mut Sink<L>, slot: L::Slot) {
    (sink.copied_counters).retain(|&(copier, .., of_copy)| copier != slot || !of_copy);
}

/// The counters on the permanent in `slot`, +1/+1 counters first.
fn in_order<L: Layout>(s: &State<L>, slot: L::Slot) -> Vec<(CounterKind, L::Count)> {
    let mut counters: Vec<_> = s.counters(slot).iter().collect();
    counters.sort_by_key(|&(kind, _)| kind != CounterKind::PlusOne);
    counters
}

/// Has the object in `slot` enter with one more counter of each kind now on the permanent in `source`,
/// however many of a kind that has (see [CR 122.1]): "Counters with the same name or description are
/// interchangeable."
///
/// [CR 122.1]: https://yawgatog.com/resources/magic-rules/#R1221
#[cold]
#[inline(never)]
pub(super) fn give_one_of_each<L: Layout>(
    s: &State<L>,
    sink: &mut Sink<L>,
    slot: L::Slot,
    entry: &mut Entry<L>,
    source: L::Slot,
) -> Result<(), Full> {
    for (kind, _) in in_order(s, source) {
        add(sink, slot, entry, kind, L::Count::ONE)?;
    }
    Ok(())
}

/// Has `cards`, about to return together with `entry`, enter with the counters noted as they were
/// exiled ([`State::noted_counters`]), of as many kinds as there are. Several cards were one merged or
/// melded permanent, whose note one of them keeps, and the same is done to each (see [CR 731.3c]): "If that
/// effect causes actions to be taken upon those objects, the same actions are taken upon each of them."
///
/// [CR 731.3c]: https://yawgatog.com/resources/magic-rules/#R7313c
#[cold]
#[inline(never)]
pub(crate) fn enters_with_noted<L: Layout>(
    s: &State<L>,
    sink: &mut Sink<L>,
    cards: Bitboard<L::Slot>,
    entry: &mut Entry<L>,
) -> Result<(), Full> {
    let found = (s.unstacked(cards).sorted(|slot| slot).into_iter())
        .map(|slot| (slot, s.noted_counters(slot)))
        .find(|(_, noted)| !noted.is_empty());
    let Some((keeper, mut noted)) = found else {
        return Ok(());
    };
    noted.sort_by_key(|&(kind, _)| kind != CounterKind::PlusOne);
    for (kind, n) in noted {
        add(sink, keeper, entry, kind, n)?;
    }
    // The entry is that of every card. What it has no room for waits for each card apart.
    let waiting: Vec<_> = (sink.copied_counters.iter())
        .filter(|&&(by, ..)| by == keeper)
        .copied()
        .collect();
    for slot in s.unstacked(cards).sorted(|slot| slot) {
        if slot != keeper {
            (sink.copied_counters)
                .extend(waiting.iter().map(|&(_, kind, n, of)| (slot, kind, n, of)));
        }
    }
    Ok(())
}

/// Adds `n` counters of `kind` to what the object in `slot` enters with: in `entry` where it has the
/// kind or has room for it, and otherwise in the sink, with those of the kind that wait there, so that
/// a kind is one sum.
pub(in crate::replacement) fn add<L: Layout>(
    sink: &mut Sink<L>,
    slot: L::Slot,
    entry: &mut Entry<L>,
    kind: CounterKind,
    n: L::Count,
) -> Result<(), Full> {
    add_from(sink, slot, entry, (kind, n), false)
}

/// [`add`], with whether the counters are of the permanent copied. Those of a copy wait apart from
/// the others, so that [`forget`] can take them back.
fn add_from<L: Layout>(
    sink: &mut Sink<L>,
    slot: L::Slot,
    entry: &mut Entry<L>,
    (kind, n): (CounterKind, L::Count),
    of_copy: bool,
) -> Result<(), Full> {
    let mut waiting = sink.copied_counters.iter_mut();
    let same = waiting.find(|(by, other, _, of)| *by == slot && *other == kind && *of == of_copy);
    if let Some((_, _, have, _)) = same {
        *have = have.checked_add(n).ok_or_else(Full::here)?;
        return Ok(());
    }
    let mut held = 0;
    let mut has = false;
    for &(other, _) in std::iter::once(&entry.counters)
        .chain(&entry.additional)
        .flatten()
    {
        held += 1;
        has |= other == kind;
    }
    if has || held < IN_ENTRY && kind != CounterKind::Lore {
        entry.enters_with(kind, n)
    } else {
        sink.copied_counters.push((slot, kind, n, of_copy));
        Ok(())
    }
}

/// Takes the counters waiting for the object in `slot` out of the sink. Those of a kind that
/// `entry` has too join the entry's, because the counters of a kind are one sum to the effects that
/// change how many a permanent enters with. Returns the others, each kind once, with whether all
/// of them are of a copy.
#[cold]
#[inline(never)]
pub(super) fn merge<L: Layout>(
    sink: &mut Sink<L>,
    slot: L::Slot,
    entry: &mut Entry<L>,
) -> Result<Vec<(CounterKind, L::Count, bool)>, Full> {
    let mut others: Vec<(CounterKind, L::Count, bool)> = Vec::new();
    for (_, kind, n, of_copy) in
        (sink.copied_counters).extract_if(.., |&mut (copier, ..)| copier == slot)
    {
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
        } else if let Some((_, have, all)) = others.iter_mut().find(|(other, ..)| *other == kind) {
            *have = have.checked_add(n).ok_or_else(Full::here)?;
            *all &= of_copy;
        } else {
            others.push((kind, n, of_copy));
        }
    }
    Ok(others)
}

/// Puts the waiting counters on the permanents of the batch that just arrived, before anything
/// triggers on them.
#[cold]
#[inline(never)]
pub(in crate::replacement) fn put_waiting<L: Layout>(
    s: &mut State<L>,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    for (slot, kind, n, _) in std::mem::take(&mut sink.copied_counters) {
        if let Some(permanent) = s.permanent_at(slot) {
            let object = s.current(ObjectRef::from(permanent)).expect("just arrived");
            let _ = s.add_counters(object, kind, n, false)?;
        }
    }
    Ok(())
}
