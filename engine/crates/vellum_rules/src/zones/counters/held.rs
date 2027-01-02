//! Putting held batches of counters and counters put by a named player.
//!
//! Implements: none. Helper for the parent module's counter placement.

use vellum_card::{Amount, Objects, Players};
use vellum_kernel::Number as _;

use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue};
use crate::replacement::event::CounterAction;
use crate::state::CounterKind;

use super::{Putter, add, counters_on, listened, off_the_battlefield, put_with, together};

/// The room for one of every kind of counter, which a `Small` list, holding at most 255, may
/// not have. Putting more than that at once is [`Full`] there, and the game goes on in `Large`.
const EVERY_KIND: usize = {
    let kinds = CounterKind::ALL.len();
    let small = u8::MAX as usize;
    if kinds < small { kinds } else { small }
};

/// [`CounterEffect::PutCountersOf`](vellum_card::CounterEffect::PutCountersOf): "Put [from]'s counters on
/// [to]". Each permanent of `to` is given as many counters of each kind as the objects of `from`
/// have, or for one that has left the battlefield had as it last existed there (see [CR 608.2h]):
/// "if it’s no longer in that zone ... the effect uses the object’s last known information." No
/// counter leaves `from`, so nothing is moved (see CR 122.5). The counters are put by an effect
/// and at once, so a "one or more" ability triggers once for them. The outcome is the counters
/// put.
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
#[cold]
#[inline(never)]
pub(crate) fn put_all_of<L: Layout>(
    run: &mut Run<'_, '_, L>,
    from: Objects,
    to: Objects,
) -> Result<Outcome<L>, Full> {
    let mut held: L::Queue<Option<(CounterKind, L::Count)>, EVERY_KIND> = Default::default();
    for &kind in CounterKind::ALL {
        let count = run.scene().amount(Amount::Counters(from, kind))?;
        if !count.is_zero() {
            held.push(Some((kind, count)))?;
        }
    }
    let you = run.you();
    put_held(run, held.as_slice(), to, you)
}

/// [`CounterEffect::AddCounterKinds`](vellum_card::CounterEffect::AddCounterKinds): "Put a +1/+1 counter and a
/// trample counter on [to]", put by an effect and at once, as [`put_all_of`] puts its counters.
#[cold]
#[inline(never)]
pub(crate) fn put_kinds<L: Layout>(
    run: &mut Run<'_, '_, L>,
    to: Objects,
    kinds: &[(CounterKind, u8)],
) -> Result<Outcome<L>, Full> {
    let mut held: L::Queue<Option<(CounterKind, L::Count)>, EVERY_KIND> = Default::default();
    for &(kind, count) in kinds {
        held.push(Some((kind, L::Count::from(count))))?;
    }
    let you = run.you();
    put_held(run, held.as_slice(), to, you)
}

/// [`CounterEffect::PutOneOfEachTriggeredCounterKind`](vellum_card::CounterEffect::PutOneOfEachTriggeredCounterKind):
/// "put one of each of those kinds of counters on [to]", the kinds that the event which made the
/// ability trigger put, as the ability carries them ([`crate::state::State::carry_counter_kind`]). They are put
/// by an effect and at once, as [`put_all_of`] puts its counters.
#[cold]
#[inline(never)]
pub(crate) fn put_triggered_kinds<L: Layout>(
    run: &mut Run<'_, '_, L>,
    to: Objects,
) -> Result<Outcome<L>, Full> {
    let mut one_of_each: L::Queue<Option<(CounterKind, L::Count)>, EVERY_KIND> = Default::default();
    let info = run.scene().subject.info;
    for &kind in CounterKind::ALL {
        if run.state().carries_counter_kind(info, kind) {
            one_of_each.push(Some((kind, L::Count::ONE)))?;
        }
    }
    let you = run.you();
    put_held(run, one_of_each.as_slice(), to, you)
}

/// [`CounterEffect::PutTriggeredCounters`](vellum_card::CounterEffect::PutTriggeredCounters): "put the same
/// number and kind of counters on [to]", as the event that made the ability trigger put
/// ([`crate::state::State::carry_counter_kind_count`]).
#[cold]
#[inline(never)]
pub(crate) fn put_triggered_counters<L: Layout>(
    run: &mut Run<'_, '_, L>,
    to: Objects,
) -> Result<Outcome<L>, Full> {
    let you = run.you();
    put_triggered_counters_by(run, to, you)
}

/// [`CounterChoice::RepeatPlacedCounters`](vellum_card::CounterChoice::RepeatPlacedCounters):
/// [`put_triggered_counters`] done by the player who put the counters of the event, "they put the
/// same number and kind of counters on [to]". One who has left the game puts none.
#[cold]
#[inline(never)]
pub(crate) fn repeat_placed_counters<L: Layout>(
    run: &mut Run<'_, '_, L>,
    to: Objects,
) -> Result<Outcome<L>, Full> {
    let Some(by) = run.one(vellum_card::Players::ThatPlayer) else {
        return Ok(Outcome::NOTHING);
    };
    if !run.state().players().contains(by) {
        return Ok(Outcome::NOTHING);
    }
    put_triggered_counters_by(run, to, by)
}

fn put_triggered_counters_by<L: Layout>(
    run: &mut Run<'_, '_, L>,
    to: Objects,
    by: Seat,
) -> Result<Outcome<L>, Full> {
    let mut held: L::Queue<Option<(CounterKind, L::Count)>, EVERY_KIND> = Default::default();
    let info = run.scene().subject.info;
    for &kind in CounterKind::ALL {
        let count = run.state().carried_counter_kind_count(info, kind);
        if !count.is_zero() {
            held.push(Some((kind, count)))?;
        }
    }
    put_held(run, held.as_slice(), to, by)
}

/// [`CounterEffect::AddCountersBy`](vellum_card::CounterEffect::AddCountersBy): "Target player
/// puts a +1/+1 counter on each creature they control." The player `who` names puts them (see
/// [CR 122.6](https://yawgatog.com/resources/magic-rules/#R1226): "Some spells and abilities refer
/// to counters being put on an object."), which is who replacement effects and triggers of
/// counters read. Nothing happens where `who` names no player (see CR 608.2b).
#[cold]
#[inline(never)]
pub(crate) fn add_by<L: Layout>(
    run: &mut Run<'_, '_, L>,
    who: Players,
    objects: Objects,
    kind: CounterKind,
    count: u8,
) -> Result<Outcome<L>, Full> {
    let Some(by) = run.scene().players(who).in_seat_order().next() else {
        return Ok(Outcome::NOTHING);
    };
    crate::zones::tokens::stack::bind_that_one(run, objects)?;
    let outcome = put_held(run, &[Some((kind, L::Count::from(count)))], objects, by)?;
    put_with::put(run, kind, outcome.got_counters)?;
    if !outcome.objects.is_empty() && !matches!(objects, Objects::And(..)) {
        return Ok(outcome);
    }
    outcome.with(off_the_battlefield(
        run,
        objects,
        kind,
        Amount::Fixed(count),
        true,
        by,
    )?)
}

/// Has `by` put the counters in `held` on each permanent of `to`, all at once.
fn put_held<L: Layout>(
    run: &mut Run<'_, '_, L>,
    held: &[Option<(CounterKind, L::Count)>],
    to: Objects,
    by: Seat,
) -> Result<Outcome<L>, Full> {
    let permanents = run.permanents(to);
    let before = counters_on(run, permanents, None);
    let by = Putter::effect(by);
    let mut together = listened(run.game().table).then(|| together::Together::new(by));
    let mut left = permanents;
    while let Some(object) = run.state().next_permanent(&mut left) {
        for &(kind, count) in held.iter().flatten() {
            match &mut together {
                Some(together) => {
                    together.add(run.game(), object, kind, count, CounterAction::Plain)?;
                }
                None => add(run.game(), object, kind, count, by)?,
            }
        }
    }
    if let Some(together) = together {
        let game = run.game();
        together.finish(game.state, game.table)?;
    }
    let after = counters_on(run, permanents, None);
    let mut outcome = Outcome::of_count(
        permanents.slots(),
        L::Count::try_from_u64(after.abs_diff(before)).ok_or(Full::here())?,
    );
    if after > before {
        outcome.got_counters = permanents.slots();
    }
    Ok(outcome)
}
