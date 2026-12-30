//! Counters one instruction puts on several permanents, in a game with an ability that
//! listens for counters put. Each placement is matched as it happens, except by the "one or
//! more counters are put on [a permanent]" abilities, which see all of them once the
//! instruction is done and trigger once for each permanent (see CR 603.2c).
//!
//! Implements: none. Puts counters as its parent module does (CR 122.6).

use vellum_card::{Amount, Objects, TriggerEvent};
use vellum_kernel::reference::Permanent;

use crate::continuous::layers;
use crate::fixed::Full;
use crate::game::Game;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Number as _, Queue};
use crate::replacement::event::{CounterAction, Event, EventKind};
use crate::stack::trigger::{self, Placement};
use crate::state::{CounterKind, State};
use crate::table::GameTable;

/// The most placements one instruction makes in `Small`; one more makes the game continue in
/// `Large`.
const MOST: usize = 32;

/// Whether the game has an ability that listens for counters put, so that an instruction
/// putting counters on several permanents puts them together ([`Together`]).
#[inline]
pub(crate) fn listened(t: &GameTable) -> bool {
    t.listens_anywhere().hears(EventKind::CountersPut)
}

/// The placements of one instruction so far.
pub(crate) struct Together<L: Layout> {
    by: super::Putter,
    placed: L::Queue<Option<Placement<L>>, MOST>,
}

impl<L: Layout> Together<L> {
    /// No placement yet of an instruction that has `by` put counters.
    pub(crate) fn new(by: super::Putter) -> Self {
        Self {
            by,
            placed: Default::default(),
        }
    }

    /// Puts `amount` counters of `kind` on `object` by an effect, as [`super::add`] does, and
    /// matches the placement against every listener but those [`Self::finish`] matches.
    pub(crate) fn add(
        &mut self,
        game: &mut Game<'_, L>,
        object: Permanent<L>,
        kind: CounterKind,
        amount: L::Count,
        action: CounterAction,
    ) -> Result<(), Full> {
        let placed = put_apart(game, object, kind, amount, self.by, action)?;
        if placed.is_some() {
            self.placed.push(placed)?;
        }
        Ok(())
    }

    /// Matches `e`, counters put on a permanent, against every listener but those
    /// [`Self::finish`] matches, and keeps the placement for them.
    pub(crate) fn matched(
        &mut self,
        s: &mut State<L>,
        t: &GameTable,
        e: &Event<L>,
    ) -> Result<(), Full> {
        let placed = placement(e);
        if placed.is_some() {
            self.placed.push(placed)?;
        }
        trigger::match_apart(s, t, e)
    }

    /// Matches the "one or more" abilities against every placement, and then notes each one
    /// for the turn: the placements of one instruction are one time ([`super::note_put`]).
    pub(crate) fn finish(self, s: &mut State<L>, t: &GameTable) -> Result<(), Full> {
        trigger::match_batched_counters(s, t, self.placed.as_slice())?;
        super::note_put(s, t, self.placed.as_slice())
    }

    /// Whether any counter was put so far, after the replacement effects of counters.
    fn any_put(&self) -> bool {
        (self.placed.iter().flatten()).any(|&(_, _, amount, _)| !amount.is_zero())
    }
}

/// The placement `e` is, if it is one of counters put on a permanent.
fn placement<L: Layout>(e: &Event<L>) -> Option<Placement<L>> {
    let &Event::CountersAdded {
        object,
        kind,
        amount,
        by,
        ..
    } = e
    else {
        return None;
    };
    Some((object, kind, amount, by))
}

/// Puts `amount` counters of `kind` on `object`, as [`super::add`] does, matches the placement
/// against every listener but the "one or more" ones, and returns it for the caller to match those
/// against once all the counters put at the same time are.
pub(super) fn put_apart<L: Layout>(
    game: &mut Game<'_, L>,
    object: Permanent<L>,
    kind: CounterKind,
    amount: L::Count,
    by: super::Putter,
    action: CounterAction,
) -> Result<Option<Placement<L>>, Full> {
    let Some(e) = super::place(game, object, kind, amount, by, action)? else {
        return Ok(None);
    };
    refresh(game)?;
    trigger::match_apart(game.state, game.table, &e)?;
    let placed = placement(&e);
    game.sink.push(e);
    Ok(placed)
}

/// Applies the continuous effects again if the counters just put made their results stale, so
/// that the abilities that trigger on them are those there are now.
pub(super) fn refresh<L: Layout>(game: &mut Game<'_, L>) -> Result<(), Full> {
    if game.state.is_derived_stale() {
        layers::refresh_stale(game.state, game.table, game.sink)?;
        crate::game::designations::check_permanents(game.state, game.table, game.sink)?;
    }
    Ok(())
}

/// [`super::add_instruction`] with its counters put together.
#[cold]
#[inline(never)]
pub(super) fn add_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    kind: CounterKind,
    count: Amount,
    action: CounterAction,
) -> Result<Outcome<L>, Full> {
    let mut together = Together::new(super::Putter::resolving(run));
    let outcome = super::change(run, objects, kind, count, |game, object, kind, n| {
        together.add(game, object, kind, n, action)
    })?;
    // A training or evolve ability puts its counter on its own creature alone (see CR 702.149a,
    // see CR 702.100a), and a mentor ability on its one target (see CR 702.134a).
    let table = run.game().table;
    let entry = &run.resolution().entry;
    let source = entry.object();
    let grown = entry
        .ability_in(table)
        .zip(source)
        .and_then(|(ability, creature)| {
            if ability.is_mentor() {
                let target = run.state().next_permanent(&mut run.permanents(objects))?;
                Some((creature, target.into(), TriggerEvent::Mentors))
            } else if !together.any_put() {
                None
            } else if ability.is_training() {
                Some((creature, creature, TriggerEvent::Trains))
            } else {
                (ability.is_evolve()).then_some((creature, creature, TriggerEvent::Evolves))
            }
        });
    let game = run.game();
    together.finish(game.state, game.table)?;
    if let Some((creature, grown, event)) = grown {
        refresh(game)?;
        trigger::grown(game.state, game.table, creature, grown, event)?;
    }
    Ok(outcome)
}

/// [`super::double`] with its counters put together.
#[cold]
#[inline(never)]
pub(super) fn double<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    kind: Option<CounterKind>,
) -> Result<Outcome<L>, Full> {
    let mut together = Together::new(super::Putter::effect(run.you()));
    let outcome = super::double_with(run, objects, kind, |game, object, kind, n| {
        together.add(game, object, kind, n, CounterAction::Plain)
    })?;
    let game = run.game();
    together.finish(game.state, game.table)?;
    Ok(outcome)
}
