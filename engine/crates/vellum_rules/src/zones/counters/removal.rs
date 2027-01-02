//! Removing counters from objects (see [CR 122](https://yawgatog.com/resources/magic-rules/#R122)),
//! and recording which player removed them, which "whenever you remove a counter" reads. A rule
//! that removes counters, as damage to a planeswalker does, names no player.
//!
//! Implements: none. The counter rules are the parent module's.

use vellum_card::{Amount, Objects};
use vellum_kernel::Number as _;
use vellum_kernel::reference::Permanent;

use super::{any, change, counters_on, off_the_battlefield};
use crate::card::Stop;
use crate::continuous::rule_change;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, UnsignedNumber};
use crate::replacement::event::Event;
use crate::state::{CounterKind, ObjectRef, State};
use crate::table::GameTable;

/// Removes up to `amount` counters of a kind from a permanent: as many as it has
/// (see [CR 609.3](https://yawgatog.com/resources/magic-rules/#R6093)).
#[inline]
pub fn remove<L: Layout>(
    game: &mut Game<'_, L>,
    object: Permanent<L>,
    kind: CounterKind,
    amount: L::Count,
    by: Option<Seat>,
) -> Result<(), Full> {
    let Some(object) = game.state.permanent(object.into()) else {
        return Ok(());
    };
    remove_from_object(game, object.into(), kind, amount, by)
}

/// Removes counters from an object whose own ability can use them outside the battlefield
/// (see [CR 113.6]). The caller's cost determines the source's zone.
///
/// [CR 113.6]: https://yawgatog.com/resources/magic-rules/#R1136
#[inline]
pub(crate) fn remove_from_object<L: Layout>(
    game: &mut Game<'_, L>,
    object: ObjectRef<L>,
    kind: CounterKind,
    amount: L::Count,
    by: Option<Seat>,
) -> Result<(), Full> {
    let slot = object.slot;
    let Some(e) = take(game, object, kind, amount, by)? else {
        return Ok(());
    };
    game.settle(e)?;
    crate::continuous::bound::settle_without_counters(game.state, game.table, game.sink, slot, kind)
}

/// Takes the counters of [`remove_from_object`] and returns the event for the caller to settle.
#[inline]
pub(super) fn take<L: Layout>(
    game: &mut Game<'_, L>,
    object: ObjectRef<L>,
    kind: CounterKind,
    amount: L::Count,
    by: Option<Seat>,
) -> Result<Option<Event<L>>, Full> {
    let Some(object) = game.state.current(object) else {
        return Ok(None);
    };
    let slot = object.reference().slot;
    if game.state.permanent_at(slot).is_some()
        && rule_change::permanent_cant_remove_counters(game.state, game.table, slot, kind)
    {
        return Ok(None);
    }
    let amount = amount.min(game.state.counters_of(slot, kind));
    if amount.is_zero() {
        return Ok(None);
    }
    note_removed(game.state, game.table, slot, kind, amount)?;
    let layered = game.state.layers_read_counters(game.table, slot, kind);
    let e = game.state.remove_counters(object, kind, amount, layered);
    Ok(Some(e.removed_by(by)))
}

/// Counts `amount` counters of `kind` about to be removed from the object in `slot` for the
/// player who controls it, in a game where a card counts the removals of a kind
/// ([`vellum_card::Tally::CountersRemoved`]). One load of the table in any other.
#[inline]
pub(crate) fn note_removed<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    slot: L::Slot,
    kind: CounterKind,
    amount: L::Count,
) -> Result<(), Full> {
    if t.tallies().removed().is_empty() {
        return Ok(());
    }
    count_removed(s, t, slot, kind, amount)
}

/// [`note_removed`] in a game that counts some kind. Only a permanent's counters are counted, and
/// of a stack of tokens those of each token.
#[cold]
#[inline(never)]
fn count_removed<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    slot: L::Slot,
    kind: CounterKind,
    amount: L::Count,
) -> Result<(), Full> {
    let counted = t.tallies().removed().iter().find(|(of, _)| *of == kind);
    let Some(&(_, place)) = counted.filter(|_| s.object(slot).on_battlefield()) else {
        return Ok(());
    };
    let all = (amount.to_u64().checked_mul(s.multiplicity(slot)))
        .and_then(L::Count::try_from_u64)
        .ok_or(Full::here())?;
    s.count_at(t, place, s.controller(slot), all)
}

/// [`CounterEffect::RemoveCounters`](vellum_card::CounterEffect::RemoveCounters): "Remove [count] [kind]
/// counters from [objects]", as many as each has (see CR 609.3). The outcome is the counters
/// removed. Counters of any kind, and "up to" a number, are [`any::remove_instruction`]'s.
pub(crate) fn remove_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    kind: Option<CounterKind>,
    count: Amount,
    up_to: bool,
) -> Result<Outcome<L>, Stop> {
    let Some(kind) = kind.filter(|_| !up_to) else {
        return any::remove_instruction(run, objects, kind, count, up_to);
    };
    let by = Some(run.you());
    let outcome = change(run, objects, kind, count, |game, object, kind, n| {
        remove(game, object, kind, n, by)
    })?;
    if !outcome.objects.is_empty() && !matches!(objects, Objects::And(..)) {
        return Ok(outcome);
    }
    Ok(outcome.with(off_the_battlefield(
        run,
        objects,
        kind,
        count,
        false,
        run.you(),
    )?)?)
}

/// [`CounterEffect::RemoveAllCounters`](vellum_card::CounterEffect::RemoveAllCounters): "Remove all
/// counters from [objects]", every kind each has (see CR 122.1). The outcome is the counters
/// removed.
pub(crate) fn remove_all_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
) -> Result<Outcome<L>, Full> {
    let permanents = run.permanents(objects);
    let before = counters_on(run, permanents, None);
    let by = Some(run.you());
    let mut left = permanents;
    while let Some(object) = run.state().next_permanent(&mut left) {
        // Each kind it has; `remove` takes as many as there are.
        for &kind in CounterKind::ALL {
            remove(run.game(), object, kind, L::Count::MAX, by)?;
        }
    }
    let after = counters_on(run, permanents, None);
    Ok(Outcome::of_count(
        permanents.slots(),
        L::Count::try_from_u64(after.abs_diff(before)).ok_or(Full::here())?,
    ))
}
