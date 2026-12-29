//! Counters (see [CR 122](https://yawgatog.com/resources/magic-rules/#R122)).
//!
//! Implements: CR 122.1d, CR 122.5, CR 122.6, CR 701.10e

use vellum_kernel::Number as _;

use vellum_card::{Amount, Objects, Players};

use crate::bitboard::Bitboard;
use vellum_kernel::effects::{Continuous, Subject};
use vellum_kernel::reference::{Permanent, Permanents};

use crate::card::Stop;
use crate::continuous::rule_change;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue, UnsignedNumber};
use crate::replacement;
use crate::replacement::event::{self, CounterAction, Event, Sink};
use crate::stack::delayed_triggers::per_counter;
use crate::state::{CounterKind, Duration, ObjectRef, RuleKind, State, Zone};
use crate::table::GameTable;

pub(crate) mod any;
pub(crate) mod at_once;
pub(crate) mod copied_keywords;
pub(crate) mod distribute;
pub(crate) mod each_kind;
pub(crate) mod moved;
mod noted;
mod picked;
mod putter;
pub(crate) mod random;
mod together;
pub(crate) mod up_to;
pub(crate) use noted::note_put;
pub(crate) use picked::{add_one_to_each, add_picked, add_to_both};
pub use putter::Putter;
pub(crate) use together::{Together, listened};

/// Puts `amount` counters of a kind on a permanent
/// ([CR 122.6](https://yawgatog.com/resources/magic-rules/#R1226)), as many as the
/// replacement effects of counters leave ([`replacement::counters`]). `by` says who puts them.
/// One that has changed zones since gets none (see CR 400.7).
#[inline]
pub fn add<L: Layout>(
    game: &mut Game<'_, L>,
    object: Permanent<L>,
    kind: CounterKind,
    amount: L::Count,
    by: Putter,
) -> Result<(), Full> {
    add_with_cause(game, object, kind, amount, by, CounterAction::Plain)
}

/// Puts counters on a permanent as part of an amass action.
#[cold]
#[inline(never)]
pub(crate) fn add_amass<L: Layout>(
    game: &mut Game<'_, L>,
    object: Permanent<L>,
    kind: CounterKind,
    amount: L::Count,
    by: Putter,
) -> Result<(), Full> {
    add_with_cause(game, object, kind, amount, by, CounterAction::Amass)
}

#[inline]
fn add_with_cause<L: Layout>(
    game: &mut Game<'_, L>,
    object: Permanent<L>,
    kind: CounterKind,
    amount: L::Count,
    by: Putter,
    action: CounterAction,
) -> Result<(), Full> {
    let Some(object) = game.state.current(ObjectRef::from(object)) else {
        return Ok(());
    };
    let slot = object.reference().slot;
    if amount.is_zero()
        || !game.state.object(slot).on_battlefield()
        || rule_change::permanent_cant_get_counters(game.state, game.table, slot, kind)
    {
        return Ok(());
    }
    let amount = replacement::counters(
        game.state,
        game.table,
        game.sink,
        replacement::Counters {
            on: slot,
            kind,
            amount,
            by_effect: by.effect,
            by: by.player,
            modular: by.modular,
        },
    )?;
    if kind == CounterKind::Lore {
        return add_lore(game, object, amount, by);
    }
    let layered = game.state.layers_read_counters(game.table, slot, kind);
    let e = if action == CounterAction::Plain {
        game.state.add_counters(object, kind, amount, layered)?
    } else {
        game.state
            .add_action_counters(object, kind, amount, layered, action)?
    };
    game.settle(by.put(e))
}

/// Puts the counters of [`add_with_cause`] on the permanent by an effect, and returns the event
/// of it for the caller to settle ([`Together`]). Lore counters, which also match chapter
/// abilities, are settled here. Out of line: only a game with an ability that listens for
/// counters put comes here.
#[cold]
#[inline(never)]
fn place<L: Layout>(
    game: &mut Game<'_, L>,
    object: Permanent<L>,
    kind: CounterKind,
    amount: L::Count,
    by: Putter,
    action: CounterAction,
) -> Result<Option<Event<L>>, Full> {
    let Some(object) = game.state.current(ObjectRef::from(object)) else {
        return Ok(None);
    };
    let slot = object.reference().slot;
    if amount.is_zero()
        || !game.state.object(slot).on_battlefield()
        || rule_change::permanent_cant_get_counters(game.state, game.table, slot, kind)
    {
        return Ok(None);
    }
    let amount = replacement::counters(
        game.state,
        game.table,
        game.sink,
        replacement::Counters {
            on: slot,
            kind,
            amount,
            by_effect: by.effect,
            by: by.player,
            modular: by.modular,
        },
    )?;
    if kind == CounterKind::Lore {
        add_lore(game, object, amount, by)?;
        return Ok(None);
    }
    let layered = game.state.layers_read_counters(game.table, slot, kind);
    let e = if action == CounterAction::Plain {
        game.state.add_counters(object, kind, amount, layered)?
    } else {
        game.state
            .add_action_counters(object, kind, amount, layered, action)?
    };
    Ok(Some(by.put(e)))
}

/// Lore placement also matches any chapter thresholds it crosses (see CR 715.2b).
#[cold]
#[inline(never)]
fn add_lore<L: Layout>(
    game: &mut Game<'_, L>,
    object: vellum_kernel::reference::Current<ObjectRef<L>>,
    amount: L::Count,
    by: Putter,
) -> Result<(), Full> {
    let slot = object.reference().slot;
    let kind = CounterKind::Lore;
    let before = game.state.counters_of(slot, kind);
    let layered = game.state.layers_read_counters(game.table, slot, kind);
    let e = game.state.add_counters(object, kind, amount, layered)?;
    if game.table.can(crate::table::Capability::LorePutBy) {
        game.state.note_lore_put(slot, by.player)?;
    }
    game.settle(by.put(e))?;
    if game.table.can(crate::table::Capability::Saga) {
        crate::saga::match_lore(game.state, game.table, slot, before)?;
    }
    Ok(())
}

/// The replacement effect of stun counters ([CR 122.1d]): "One or more stun counters on a
/// permanent create a single replacement effect that stops the permanent from untapping. That
/// effect is “If a permanent with a stun counter on it would become untapped, instead remove a
/// stun counter from it.”" Called for a tapped `permanent` that would untap, whether in its
/// controller's untap step or by an effect. Returns whether it had a stun counter, in which
/// case one counter came off and the permanent stays tapped.
///
/// [CR 122.1d]: https://yawgatog.com/resources/magic-rules/#R1221d
#[cold]
#[inline(never)]
pub(crate) fn stun_instead_of_untap<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    permanent: Permanent<L>,
) -> Result<bool, Full> {
    let slot = permanent.slot();
    if s.counters_of(slot, CounterKind::Stun).is_zero() {
        return Ok(false);
    }
    let Some(object) = s.current(ObjectRef::from(permanent)) else {
        return Ok(false);
    };
    note_removed(s, t, slot, CounterKind::Stun, L::Count::ONE)?;
    let layered = s.layers_read_counters(t, slot, CounterKind::Stun);
    let e = s.remove_counters(object, CounterKind::Stun, L::Count::ONE, layered);
    event::settle(s, t, sink, e)?;
    Ok(true)
}

/// Removes up to `amount` counters of a kind from a permanent: as many as it has
/// (see [CR 609.3](https://yawgatog.com/resources/magic-rules/#R6093)).
#[inline]
pub fn remove<L: Layout>(
    game: &mut Game<'_, L>,
    object: Permanent<L>,
    kind: CounterKind,
    amount: L::Count,
) -> Result<(), Full> {
    let Some(object) = game.state.permanent(object.into()) else {
        return Ok(());
    };
    remove_from_object(game, object.into(), kind, amount)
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
) -> Result<(), Full> {
    let Some(object) = game.state.current(object) else {
        return Ok(());
    };
    let slot = object.reference().slot;
    let amount = amount.min(game.state.counters_of(slot, kind));
    if amount.is_zero() {
        return Ok(());
    }
    note_removed(game.state, game.table, slot, kind, amount)?;
    let layered = game.state.layers_read_counters(game.table, slot, kind);
    let e = game.state.remove_counters(object, kind, amount, layered);
    game.settle(e)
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

/// [`Effect::AddCounters`](vellum_card::Effect::AddCounters): "Put [count] [kind] counters on
/// [objects]" (see CR 122.1). The outcome is the counters put.
pub(crate) fn add_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    kind: CounterKind,
    count: Amount,
) -> Result<Outcome<L>, Full> {
    if let Amount::Divided { spec, total } = count {
        return add_divided(run, spec, kind, total);
    }
    if let Amount::OfEach(amount) = count {
        return picked::add_of_each(run, objects, kind, *amount);
    }
    // An effect puts these counters.
    let outcome = if together::listened(run.game().table) {
        together::add_instruction(run, objects, kind, count, CounterAction::Plain)?
    } else {
        let by = Putter::resolving(run);
        change(run, objects, kind, count, |game, object, kind, n| {
            add(game, object, kind, n, by)
        })?
    };
    if !outcome.objects.is_empty() && !matches!(objects, Objects::And(..)) {
        return Ok(outcome);
    }
    outcome.with(off_the_battlefield(run, objects, kind, count, true)?)
}

/// Puts +1/+1 counters on the land an earthbend names (see CR 701.66a). The event says that
/// earthbend put them, so that a view can show it.
#[cold]
#[inline(never)]
pub(crate) fn add_earthbend<L: Layout>(
    run: &mut Run<'_, '_, L>,
    lands: Objects,
    count: Amount,
) -> Result<Outcome<L>, Full> {
    let (kind, action) = (CounterKind::PlusOne, CounterAction::Earthbend);
    if together::listened(run.game().table) {
        return together::add_instruction(run, lands, kind, count, action);
    }
    let by = Putter::effect(run.you());
    change(run, lands, kind, count, |game, land, kind, n| {
        add_with_cause(game, land, kind, n, by, action)
    })
}

/// Puts the announced shares of counters on each legal target (see [CR 601.2d] and see [CR 608.2b]).
/// Counters meant for a target that became illegal are lost; the other targets keep their shares.
///
/// [CR 601.2d]: https://yawgatog.com/resources/magic-rules/#R6012d
/// [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b
#[cold]
#[inline(never)]
fn add_divided<L: Layout>(
    run: &mut Run<'_, '_, L>,
    spec: vellum_card::SpecIx,
    kind: CounterKind,
    total: vellum_card::DividedTotal,
) -> Result<Outcome<L>, Full> {
    let mut remaining = match total {
        vellum_card::DividedTotal::Fixed(n) => L::Count::from(n),
        vellum_card::DividedTotal::X => run.resolution().entry.x,
        vellum_card::DividedTotal::Of(_) => {
            let resolution = run.resolution();
            crate::casting::announced_total(&resolution.entry, &resolution.damage_shares, spec)
        }
    };
    let allocated = {
        let resolution = run.resolution();
        let legal = &run.scene().registers.legal;
        let mut allocated: L::Queue<_, { crate::state::TARGETS }> = Default::default();
        let mut targets = crate::state::placed(resolution.entry.targets.as_slice())
            .filter(|&(_, target)| target.spec() == spec)
            .peekable();
        while let Some((place, target)) = targets.next() {
            let announced = resolution.damage_shares.get(place);
            let share = if targets.peek().is_none() {
                remaining
            } else {
                announced.max(L::Count::ONE)
            };
            remaining -= share;
            if legal.contains(place) {
                let object = target.as_object().expect("a permanent target");
                allocated.push_bounded((object, share));
            }
        }
        allocated
    };
    let targets = allocated.as_slice().iter().map(|&(object, _)| object);
    let before = per_counter::before(run, kind, targets);
    let mut affected = crate::bitboard::Bitboard::EMPTY;
    let mut added = 0_u32;
    let by = Putter::effect(run.you());
    if together::listened(run.game().table) {
        let mut together = together::Together::new(by);
        for &(object, share) in allocated.as_slice() {
            if let Some(permanent) = run.state().permanent(object) {
                affected.insert(object.slot);
                added = added
                    .checked_add(u32::try_from(share.to_u64()).map_err(|_| Full::here())?)
                    .ok_or(Full::here())?;
                together.add(run.game(), permanent, kind, share, CounterAction::Plain)?;
            }
        }
        let game = run.game();
        together.finish(game.state, game.table)?;
    } else {
        for &(object, share) in allocated.as_slice() {
            if let Some(permanent) = run.state().permanent(object) {
                affected.insert(object.slot);
                added = added
                    .checked_add(u32::try_from(share.to_u64()).map_err(|_| Full::here())?)
                    .ok_or(Full::here())?;
                add(run.game(), permanent, kind, share, by)?;
            }
        }
    }
    if let Some(before) = before {
        per_counter::note(run, kind, before);
    }
    Outcome::of(affected, added)
}

/// [`Effect::DoubleCounters`](vellum_card::Effect::DoubleCounters): "Double the number of
/// [kind] counters on [objects]" ([CR 701.10e]): "To double the number of a kind of counters on
/// a player or permanent, give that player or permanent as many of those counters as that
/// player or permanent already has." Each permanent is given its counters by an effect, so the
/// replacement effects of counters apply to each placement. With no kind, each kind of counter
/// the permanent has is doubled, each a placement of its own. The outcome is the counters put.
///
/// [`Full`] when the number given does not fit beside the number it has.
///
/// [CR 701.10e]: https://yawgatog.com/resources/magic-rules/#R70110e
pub(crate) fn double<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    kind: Option<CounterKind>,
) -> Result<Outcome<L>, Full> {
    if together::listened(run.game().table) {
        return together::double(run, objects, kind);
    }
    let by = Putter::effect(run.you());
    double_with(run, objects, kind, |game, object, kind, n| {
        add(game, object, kind, n, by)
    })
}

/// [`double`], giving each permanent its counters with `add`.
fn double_with<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    kind: Option<CounterKind>,
    mut add: impl FnMut(&mut Game<'_, L>, Permanent<L>, CounterKind, L::Count) -> Result<(), Full>,
) -> Result<Outcome<L>, Full> {
    let permanents = run.permanents(objects);
    let before = counters_on(run, permanents, kind);
    let mut left = permanents;
    while let Some(object) = run.state().next_permanent(&mut left) {
        let Some(kind) = kind else {
            for &kind in CounterKind::ALL {
                let has = run.state().counters_of(object.slot(), kind);
                if !has.is_zero() {
                    add(run.game(), object, kind, has)?;
                }
            }
            continue;
        };
        let has = run.state().counters_of(object.slot(), kind);
        add(run.game(), object, kind, has)?;
    }
    let after = counters_on(run, permanents, kind);
    Ok(Outcome::of_count(
        permanents.slots(),
        L::Count::try_from_u64(after.abs_diff(before)).ok_or(Full::here())?,
    ))
}

/// [`Effect::MoveCounter`](vellum_card::Effect::MoveCounter): "Move a [kind] counter from
/// [from] onto [to]" ([CR 122.5]): "If an effect says to “move” a counter, it means to remove
/// that counter from the object it’s currently on and put it onto a second object. If either of
/// these actions isn’t possible, it’s not possible to move a counter, and no counter is removed
/// from or put onto anything. This may occur if the first and second objects are the same
/// object; if the first object doesn’t have the appropriate kind of counter on it; ... or if
/// either object is no longer in the correct zone." Each side names one permanent. The counter
/// put is put by an effect, so the replacement effects of counters apply to it. The outcome is
/// the permanent given the counter. Out of line: only graft and the few cards that move
/// counters come here.
///
/// [CR 122.5]: https://yawgatog.com/resources/magic-rules/#R1225
#[cold]
#[inline(never)]
pub(crate) fn move_one<L: Layout>(
    run: &mut Run<'_, '_, L>,
    kind: Option<CounterKind>,
    from: Objects,
    to: Objects,
) -> Result<Outcome<L>, Stop> {
    let mut sources = run.permanents(from);
    let mut onto = run.permanents(to);
    let (Some(source), Some(onto)) = (
        run.state().next_permanent(&mut sources),
        run.state().next_permanent(&mut onto),
    ) else {
        return Ok(Outcome::NOTHING);
    };
    if source.slot() == onto.slot() {
        return Ok(Outcome::NOTHING);
    }
    let kind = match kind {
        Some(kind) if !run.state().counters_of(source.slot(), kind).is_zero() => Some(kind),
        Some(_) => None,
        None => any::chosen_kind(run, source.slot())?,
    };
    let Some(kind) = kind else {
        return Ok(Outcome::NOTHING);
    };
    // Putting it there isn't possible, so it isn't removed either.
    let game = run.game();
    if rule_change::permanent_cant_get_counters(game.state, game.table, onto.slot(), kind) {
        return Ok(Outcome::NOTHING);
    }
    let by = Putter::effect(run.you());
    remove(run.game(), source, kind, L::Count::ONE)?;
    add(run.game(), onto, kind, L::Count::ONE, by)?;
    Ok(Outcome::of_count(
        Bitboard::single(onto.slot()),
        L::Count::ONE,
    ))
}

/// [`Effect::PutCountersOf`](vellum_card::Effect::PutCountersOf): "Put [from]'s counters on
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
    let mut held: L::Queue<Option<(CounterKind, L::Count)>, { CounterKind::ALL.len() }> =
        Default::default();
    for &kind in CounterKind::ALL {
        let count = run.scene().amount(Amount::Counters(from, kind))?;
        if !count.is_zero() {
            held.push(Some((kind, count)))?;
        }
    }
    put_held(run, held.as_slice(), to)
}

/// [`Effect::AddCounterKinds`](vellum_card::Effect::AddCounterKinds): "Put a +1/+1 counter and a
/// trample counter on [to]", put by an effect and at once, as [`put_all_of`] puts its counters.
#[cold]
#[inline(never)]
pub(crate) fn put_kinds<L: Layout>(
    run: &mut Run<'_, '_, L>,
    to: Objects,
    kinds: &[(CounterKind, u8)],
) -> Result<Outcome<L>, Full> {
    let mut held: L::Queue<Option<(CounterKind, L::Count)>, { CounterKind::ALL.len() }> =
        Default::default();
    for &(kind, count) in kinds {
        held.push(Some((kind, L::Count::from(count))))?;
    }
    put_held(run, held.as_slice(), to)
}

/// [`Effect::PutOneOfEachTriggeredCounterKind`](vellum_card::Effect::PutOneOfEachTriggeredCounterKind):
/// "put one of each of those kinds of counters on [to]", the kinds that the event which made the
/// ability trigger put, as the ability carries them ([`State::carry_counter_kind`]). They are put
/// by an effect and at once, as [`put_all_of`] puts its counters.
#[cold]
#[inline(never)]
pub(crate) fn put_triggered_kinds<L: Layout>(
    run: &mut Run<'_, '_, L>,
    to: Objects,
) -> Result<Outcome<L>, Full> {
    let mut one_of_each: L::Queue<Option<(CounterKind, L::Count)>, { CounterKind::ALL.len() }> =
        Default::default();
    let info = run.scene().subject.info;
    for &kind in CounterKind::ALL {
        if run.state().carries_counter_kind(info, kind) {
            one_of_each.push(Some((kind, L::Count::ONE)))?;
        }
    }
    put_held(run, one_of_each.as_slice(), to)
}

/// [`Effect::PutTriggeredCounters`](vellum_card::Effect::PutTriggeredCounters): "put the same
/// number and kind of counters on [to]", as the event that made the ability trigger put
/// ([`State::carry_counter_kind_count`]).
#[cold]
#[inline(never)]
pub(crate) fn put_triggered_counters<L: Layout>(
    run: &mut Run<'_, '_, L>,
    to: Objects,
) -> Result<Outcome<L>, Full> {
    let mut held: L::Queue<Option<(CounterKind, L::Count)>, { CounterKind::ALL.len() }> =
        Default::default();
    let info = run.scene().subject.info;
    for &kind in CounterKind::ALL {
        let count = run.state().carried_counter_kind_count(info, kind);
        if !count.is_zero() {
            held.push(Some((kind, count)))?;
        }
    }
    put_held(run, held.as_slice(), to)
}

/// Puts the counters in `held` on each permanent of `to`, all at once.
fn put_held<L: Layout>(
    run: &mut Run<'_, '_, L>,
    held: &[Option<(CounterKind, L::Count)>],
    to: Objects,
) -> Result<Outcome<L>, Full> {
    let permanents = run.permanents(to);
    let before = counters_on(run, permanents, None);
    let by = Putter::effect(run.you());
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
    Ok(Outcome::of_count(
        permanents.slots(),
        L::Count::try_from_u64(after.abs_diff(before)).ok_or(Full::here())?,
    ))
}

/// [`Effect::RemoveCounters`](vellum_card::Effect::RemoveCounters): "Remove [count] [kind]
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
    let outcome = change(run, objects, kind, count, remove)?;
    if !outcome.objects.is_empty() && !matches!(objects, Objects::And(..)) {
        return Ok(outcome);
    }
    Ok(outcome.with(off_the_battlefield(run, objects, kind, count, false)?)?)
}

/// Puts counters on each card in exile and each spell `objects` names, or with `add` false removes
/// them, as suspend's special action and upkeep trigger do with time counters (see [CR 702.62a]):
/// "exile it with N time counters on it" and "remove a time counter from it", and as Lightning
/// Storm's ability does with charge counters. A spell's counters end as it leaves the stack, as any
/// object's do when it changes zones (see CR 122.2). Read only when
/// the instruction found no permanent to act on or names two sets of objects, as Dust of Moments'
/// "each permanent and each suspended card" does. No replacement effect of counters applies: each
/// one modifies counters put on a permanent or a player. The outcome is the counters put or
/// removed.
///
/// [CR 702.62a]: https://yawgatog.com/resources/magic-rules/#R70262a
#[cold]
#[inline(never)]
fn off_the_battlefield<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    kind: CounterKind,
    count: Amount,
    add: bool,
) -> Result<Outcome<L>, Full> {
    let s = run.state();
    let cards = run.scene().objects(objects) & (s.in_zone(Zone::Exile) | s.in_zone(Zone::Stack));
    if cards.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let count = run.scene().amount(count)?;
    let total = |s: &State<L>| cards.sum(|slot| s.counters_of(slot, kind).to_i64().unsigned_abs());
    let before = total(run.state());
    for &slot in run.in_game_order(cards)?.iter() {
        let object = run.state().object_ref(slot);
        let game = run.game();
        if add {
            let Some(current) = game.state.current(object) else {
                continue;
            };
            let e = game.state.add_counters(current, kind, count, false)?;
            game.settle(e)?;
        } else {
            remove_from_object(game, object, kind, count)?;
        }
    }
    let after = total(run.state());
    Ok(Outcome::of_count(
        cards,
        L::Count::try_from_u64(after.abs_diff(before)).ok_or(Full::here())?,
    ))
}

/// [`Effect::RemoveAllCounters`](vellum_card::Effect::RemoveAllCounters): "Remove all
/// counters from [objects]", every kind each has (see CR 122.1). The outcome is the counters
/// removed.
pub(crate) fn remove_all_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
) -> Result<Outcome<L>, Full> {
    let permanents = run.permanents(objects);
    let before = counters_on(run, permanents, None);
    let mut left = permanents;
    while let Some(object) = run.state().next_permanent(&mut left) {
        // Each kind it has; `remove` takes as many as there are.
        for &kind in CounterKind::ALL {
            remove(run.game(), object, kind, L::Count::MAX)?;
        }
    }
    let after = counters_on(run, permanents, None);
    Ok(Outcome::of_count(
        permanents.slots(),
        L::Count::try_from_u64(after.abs_diff(before)).ok_or(Full::here())?,
    ))
}

/// Puts counters on each permanent `objects` names, or removes them, with `change`, in the
/// order the permanents entered the battlefield.
fn change<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    kind: CounterKind,
    count: Amount,
    mut change: impl FnMut(&mut Game<'_, L>, Permanent<L>, CounterKind, L::Count) -> Result<(), Full>,
) -> Result<Outcome<L>, Full> {
    let count = run.scene().amount(count)?;
    let permanents = run.permanents(objects);
    let before = counters_on(run, permanents, Some(kind));
    let mut left = permanents;
    while let Some(object) = run.state().next_permanent(&mut left) {
        change(run.game(), object, kind, count)?;
    }
    let after = counters_on(run, permanents, Some(kind));
    Ok(Outcome::of_count(
        permanents.slots(),
        L::Count::try_from_u64(after.abs_diff(before)).ok_or(Full::here())?,
    ))
}

/// The counters of `kind` on `permanents`, or of every kind with none.
fn counters_on<L: Layout>(
    run: &Run<'_, '_, L>,
    permanents: Permanents<L>,
    kind: Option<CounterKind>,
) -> u64 {
    let s = run.state();
    permanents.slots().sum(|slot| match kind {
        Some(kind) => s.counters_of(slot, kind).to_i64().unsigned_abs(),
        None => s
            .counters(slot)
            .iter()
            .map(|(_, n)| n.to_i64().unsigned_abs())
            .sum(),
    })
}

/// Gives each player named by the instruction counters of this kind (see CR 122.1).
#[cold]
#[inline(never)]
pub(crate) fn add_player_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    who: Players,
    kind: CounterKind,
    count: Amount,
) -> Result<Outcome<L>, Full> {
    let scene = run.scene();
    let count = scene.amount(count)?;
    let players = scene.players(who);
    let by = run.you();
    let (game, _) = run.resolving();
    let mut outcome = Outcome::NOTHING;
    for player in players.in_seat_order() {
        let count = give_player_counters(game, player, by, kind, count)?;
        outcome = outcome.with(Outcome::of_count(Bitboard::EMPTY, count))?;
    }
    Ok(outcome)
}

/// Gives `player` `count` counters of `kind` (see CR 122.1), as an effect's instruction
/// "[player] gets [count] [kind] counters" does, or poison counters for toxic's damage.
/// `by` is the player who puts them, which the replacement effects of counters ask
/// ([`replacement::player_counters`]). Returns how many the player got after those.
pub(crate) fn give_player_counters<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    by: Seat,
    kind: CounterKind,
    count: L::Count,
) -> Result<L::Count, Full> {
    debug_assert!(game.table.can(crate::table::Capability::PlayerCounters));
    // An instruction before this one may have changed what the layers read.
    if !(game.table.rules_of(RuleKind::CantGetCounters)).is_empty() {
        together::refresh(game)?;
    }
    // Nothing replaces what can't happen (see CR 614.17c).
    if rule_change::cant_get_counters(game.state, game.table, player, kind) {
        return Ok(L::Count::ZERO);
    }
    let (count, starts) =
        replacement::player_counters(game.state, game.table, game.sink, player, by, kind, count)?;
    game.state.add_player_counters(player, kind, count)?;
    if let Some((card, rule)) = starts {
        let id = (game.table.rule_id(rule)).expect("a rule change its ability names");
        let change = Continuous::Rule(Subject::Player(player), id);
        (game.state).start_effect(card, change, Duration::EndOfTurn)?;
    }
    // A static ability may compare the player's counters, and what triggers on these is read after.
    together::refresh(game)?;
    if !count.is_zero() {
        let total = game.state.player_counters_of(player, kind);
        let got = replacement::event::Event::PlayerCounters {
            player,
            kind,
            count: total,
            added: count,
        };
        // "Whenever you get one or more {E}" triggers once for all of these (see CR 603.2c).
        // Only a game with such an ability matches the event.
        let heard = game.table.listens_anywhere();
        if heard.hears(replacement::event::EventKind::PlayerCounters) {
            game.settle(got)?;
        } else {
            game.sink.note(got);
        }
        // "Whenever you put one or more counters on a permanent or player" hears the same
        // counters as put by `by`.
        if heard.hears(replacement::event::EventKind::CountersPut) {
            at_once::on_player(game, player, by, count)?;
        }
    }
    Ok(count)
}
