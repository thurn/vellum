//! Time travel ([CR 701.56a]): choosing permanents and suspended cards that have time counters,
//! then putting one more on or removing one from each, all at once.
//!
//! [CR 701.56a]: https://yawgatog.com/resources/magic-rules/#R70156a
//!
//! Implements: CR 701.56a

use vellum_card::Players;

use super::{Putter, Together, listened};
use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::card::{Prompt, Purpose, Stop};
use crate::continuous::{bound, layers};
use crate::decision::{Decision, DecisionKind, Opt};
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::{Layout, Number as _};
use crate::replacement::event::{CounterAction, Event};
use crate::resolution::Resolution;
use crate::state::{CounterKind, Zone};
use crate::zones::{proliferate, tokens};

const TIME: CounterKind = CounterKind::Time;

/// One counter that `by` puts on the object in `slot`, or removes from it.
#[derive(Clone, Copy)]
struct Change<L: Layout> {
    slot: L::Slot,
    by: Seat,
    put: bool,
}

/// [`CounterChoice::TimeTravel`](vellum_card::CounterChoice::TimeTravel) ([CR 701.56a]): "To time
/// travel means to choose any number of permanents you control with one or more time counters on
/// them and/or suspended cards you own in exile with one or more time counters on them and, for
/// each of those objects, put a time counter on it or remove a time counter from it."
///
/// Each of `players`, the resolving player first, picks one object at a time
/// ([`Purpose::TimeTravel`]) until they end the choice, then says for each one, in the order
/// picked, whether to put a counter or remove one ([`Purpose::PutOrRemoveCounter`]). With no
/// object to pick a player is asked nothing. Only then do all the counters change, and only after
/// that do abilities trigger on the changes. The outcome is the objects whose time counters
/// changed, which leaves out one that can't get or lose them.
///
/// [CR 701.56a]: https://yawgatog.com/resources/magic-rules/#R70156a
#[cold]
#[inline(never)]
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
) -> Result<Outcome<L>, Stop> {
    let game = run.game();
    // An earlier instruction of the same spell may have changed who controls a permanent.
    layers::refresh(game.state, game.table, game.sink)?;
    let you = run.you();
    let players = run.scene().players(players);
    let mut changes = Vec::new();
    for player in run.state().players_in_turn_order_from(you, players) {
        let (game, resolution) = run.resolving();
        choose(game, resolution, player, &mut changes)?;
    }
    if changes.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let game = run.game();
    // One group, so that a view changes every badge together.
    game.sink.together();
    let altered = change(game, you, &changes);
    game.sink.apart();
    Ok(Outcome::acted_on(run.state(), altered?))
}

/// The permanents `player` controls with a time counter and the suspended cards they own (see
/// CR 702.62b). Another card in exile with a time counter is not suspended.
fn candidates<L: Layout>(game: &Game<'_, L>, player: Seat) -> Bitboard<L::Slot> {
    let s = &*game.state;
    let permanents = s
        .permanents()
        .slots()
        .filter(|slot| s.controller(slot) == player && !s.counters_of(slot, TIME).is_zero());
    let suspended = s
        .in_zone(Zone::Exile)
        .filter(|slot| s.object(slot).owner() == Some(player) && s.is_suspended(game.table, slot));
    permanents | suspended
}

/// Adds to `changes` what `player` chooses: the objects first, and then a direction for each.
fn choose<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    changes: &mut Vec<Change<L>>,
) -> Result<(), Stop> {
    let candidates = candidates(game, player);
    let mut chosen = Bitboard::EMPTY;
    let mut picked = Vec::new();
    loop {
        let left = candidates & !chosen;
        if left.is_empty() {
            break;
        }
        let list = proliferate::options(game, PlayerSet::NOBODY, left)?;
        let prompt = Prompt::new(Purpose::TimeTravel);
        let d = Decision::options(player, DecisionKind::ChooseUpTo, list, prompt);
        let answer = resolution.answer(game, &d)?;
        let Some(Opt::Object(slot)) = d.candidates.option(answer) else {
            break;
        };
        // One token of a stack has a slot of its own from here on, and the rest stay offered.
        let one = tokens::stack::split_one(game.state, game.sink, slot)?;
        chosen.insert(one);
        picked.push(one);
    }
    for slot in picked {
        let prompt = Prompt::new(Purpose::PutOrRemoveCounter).most(TIME as u16);
        let about = Bitboard::single(slot);
        let put = choices::yes_no(game, resolution, player, prompt, about)?;
        changes.push(Change {
            slot,
            by: player,
            put,
        });
    }
    Ok(())
}

/// Makes every one of `changes`, then matches the events of all of them against the abilities
/// that listen, and returns the objects whose time counters changed.
fn change<L: Layout>(
    game: &mut Game<'_, L>,
    you: Seat,
    changes: &[Change<L>],
) -> Result<Bitboard<L::Slot>, Full> {
    let mut altered = Bitboard::EMPTY;
    let mut events = Vec::with_capacity(changes.len());
    for &one in changes {
        let before = game.state.counters_of(one.slot, TIME);
        events.extend(event_of(game, one)?);
        if game.state.counters_of(one.slot, TIME) != before {
            altered.insert(one.slot);
        }
    }
    let mut together = listened(game.table).then(|| Together::new(Putter::effect(you)));
    for e in events {
        let on_permanent = if let Event::CountersAdded { object, .. } = &e {
            game.state.permanent_at(object.slot).is_some()
        } else {
            false
        };
        match &mut together {
            // "One or more counters" abilities see every permanent at once, below.
            Some(together) if on_permanent => {
                super::together::refresh(game)?;
                together.matched(game.state, game.table, &e)?;
                game.sink.push(e);
            }
            _ => game.settle(e)?,
        }
    }
    if let Some(together) = together {
        together.finish(game.state, game.table)?;
    }
    for one in changes.iter().filter(|one| !one.put) {
        bound::settle_without_counters(game.state, game.table, game.sink, one.slot, TIME)?;
    }
    Ok(altered)
}

/// Changes the counters of one object, and returns the event of it. None where a rule stops it.
fn event_of<L: Layout>(
    game: &mut Game<'_, L>,
    Change { slot, by, put }: Change<L>,
) -> Result<Option<Event<L>>, Full> {
    if !put {
        let object = game.state.object_ref(slot);
        return super::removal::take(game, object, TIME, L::Count::ONE, Some(by));
    }
    if let Some(permanent) = game.state.permanent_at(slot) {
        let (by, action) = (Putter::effect(by), CounterAction::Plain);
        return super::place(game, permanent, TIME, L::Count::ONE, by, action);
    }
    let Some(card) = game.state.current(game.state.object_ref(slot)) else {
        return Ok(None);
    };
    (game.state.add_counters(card, TIME, L::Count::ONE, false)).map(Some)
}
