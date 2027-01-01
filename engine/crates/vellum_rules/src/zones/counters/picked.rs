//! Counters whose number is found for each permanent before the first is put: one for each time
//! it was picked, or an amount of its own.
//!
//! Implements: none. Puts counters as its parent module does (CR 122.6).

use vellum_card::{Amount, Objects};
use vellum_kernel::Number as _;
use vellum_kernel::reference::{Permanent, Permanents};

use super::{Putter, Together, add, listened};
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::replacement::event::CounterAction;
use crate::state::CounterKind;

/// Puts `count` counters of `kind` on each of `picks` at the same time, once for each time it is
/// among them, for "for each color" ([`vellum_card::Effect::ForEachColor`]) and for the tokens
/// just created ([`vellum_card::Effect::CreateTokensWithCounters`]). The outcome is the
/// permanents that got a counter, which a permanent that can't have counters put on it did not,
/// and how many were put.
#[cold]
#[inline(never)]
pub(crate) fn add_picked<L: Layout>(
    run: &mut Run<'_, '_, L>,
    picks: &[Option<L::Slot>],
    kind: CounterKind,
    count: L::Count,
) -> Result<Outcome<L>, Full> {
    let slots: Bitboard<L::Slot> = picks.iter().flatten().copied().collect();
    let permanents = run.state().permanents_in(slots);
    let before = super::counters_on(run, permanents, Some(kind));
    let by = Putter::effect(run.you());
    let mut together = listened(run.game().table).then(|| Together::new(by));
    let mut got = Bitboard::EMPTY;
    let mut left = permanents;
    while let Some(object) = run.state().next_permanent(&mut left) {
        let slot = object.slot();
        let had = run.state().counters_of(slot, kind);
        let mut amount = L::Count::ZERO;
        for _ in picks.iter().filter(|&&pick| pick == Some(slot)) {
            amount = amount.checked_add(count).ok_or_else(Full::here)?;
        }
        let game = run.game();
        match &mut together {
            Some(together) => together.add(game, object, kind, amount, CounterAction::Plain)?,
            None => add(game, object, kind, amount, by)?,
        }
        if run.state().counters_of(slot, kind) > had {
            got.insert(slot);
        }
    }
    if let Some(together) = together {
        let game = run.game();
        together.finish(game.state, game.table)?;
    }
    let put = super::counters_on(run, permanents, Some(kind)).saturating_sub(before);
    Ok(Outcome::of_count(
        got,
        L::Count::try_from_u64(put).ok_or_else(Full::here)?,
    ))
}

/// Puts one counter of `kind` on each of `permanents` at the same time, a set the instruction
/// settled before, as assimilating does ([`vellum_card::Effect::Assimilate`]).
#[cold]
#[inline(never)]
pub(crate) fn add_one_to_each<L: Layout>(
    run: &mut Run<'_, '_, L>,
    permanents: Permanents<L>,
    kind: CounterKind,
) -> Result<(), Full> {
    let by = Putter::effect(run.you());
    let mut together = listened(run.game().table).then(|| Together::new(by));
    let mut left = permanents;
    while let Some(object) = run.state().next_permanent(&mut left) {
        let (game, one) = (run.game(), L::Count::ONE);
        match &mut together {
            Some(together) => together.add(game, object, kind, one, CounterAction::Plain)?,
            None => add(game, object, kind, one, by)?,
        }
    }
    if let Some(together) = together {
        let game = run.game();
        together.finish(game.state, game.table)?;
    }
    Ok(())
}

/// Puts `count` counters of `kind` on each permanent `first` names and on each `second` names at
/// the same time, and twice as many on one that both name
/// ([`vellum_card::CounterEffect::AddCountersToBoth`]). The outcome is what [`add_picked`] says.
#[cold]
#[inline(never)]
pub(crate) fn add_to_both<L: Layout>(
    run: &mut Run<'_, '_, L>,
    first: Objects,
    second: Objects,
    kind: CounterKind,
    count: u8,
) -> Result<Outcome<L>, Full> {
    let mut picks: Vec<Option<L::Slot>> = Vec::new();
    for objects in [first, second] {
        let mut left = run.permanents(objects);
        while let Some(object) = run.state().next_permanent(&mut left) {
            picks.push(Some(object.slot()));
        }
    }
    add_picked(run, &picks, kind, L::Count::from(count))
}

/// Puts counters of `kind` on each permanent `objects` names, as many as `amount` is for it
/// ([`Amount::OfEach`]). Every permanent's amount is read before the first counter is put, so that
/// one creature's counters change no other's number (see [CR 608.2h]): "the answer is determined
/// only once, when the effect is applied." The outcome is the counters put.
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
#[cold]
#[inline(never)]
pub(super) fn add_of_each<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    kind: CounterKind,
    amount: Amount,
) -> Result<Outcome<L>, Full> {
    let permanents = run.permanents(objects);
    let mut counts: Vec<(Permanent<L>, L::Count)> = Vec::new();
    let mut left = permanents;
    while let Some(object) = run.state().next_permanent(&mut left) {
        counts.push((object, run.amount_of_each(object.slot(), amount)?));
    }
    let before = super::counters_on(run, permanents, Some(kind));
    let by = Putter::effect(run.you());
    let mut together = listened(run.game().table).then(|| Together::new(by));
    let mut got = Bitboard::EMPTY;
    for (object, count) in counts {
        let had = run.state().counters_of(object.slot(), kind);
        let game = run.game();
        match &mut together {
            Some(together) => together.add(game, object, kind, count, CounterAction::Plain)?,
            None => add(game, object, kind, count, by)?,
        }
        if run.state().counters_of(object.slot(), kind) > had {
            got.insert(object.slot());
        }
    }
    if let Some(together) = together {
        let game = run.game();
        together.finish(game.state, game.table)?;
    }
    let put = super::counters_on(run, permanents, Some(kind)).saturating_sub(before);
    let mut outcome = Outcome::of_count(
        permanents.slots(),
        L::Count::try_from_u64(put).ok_or_else(Full::here)?,
    );
    outcome.got_counters = got;
    Ok(outcome)
}
