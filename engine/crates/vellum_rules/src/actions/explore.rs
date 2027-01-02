//! Explore ([CR 701.44](https://yawgatog.com/resources/magic-rules/#R70144)).
//!
//! Implements: CR 701.44

use vellum_card::{Act, Objects, prompt};

use super::reveal::reveal;
use super::scry;
use crate::bitboard::Bitboard;
use crate::card::{Flow, Prompt, Purpose, Stop, Types};
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::choices;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::replacement::acting;
use crate::replacement::event::{EventKind, Reason};
use crate::resolution::Resolution;
use crate::stack::trigger;
use crate::state::{CounterKind, ObjectRef, Zone};
use crate::zones;
use crate::zones::counters::{self, Putter};

/// A permanent explores ([CR 701.44a](https://yawgatog.com/resources/magic-rules/#R70144a)):
/// "that permanent's controller reveals the top card of their library. If a land card is
/// revealed this way, that player puts that card into their hand. Otherwise, that player
/// puts a +1/+1 counter on the exploring permanent and may put the revealed card into
/// their graveyard."
///
/// [CR 701.44b](https://yawgatog.com/resources/magic-rules/#R70144b): it "explores ... even
/// if some or all of those actions were impossible": with an empty library no land is
/// revealed, so it gets the counter. [CR 701.44c](https://yawgatog.com/resources/magic-rules/#R70144c):
/// "If a permanent is no longer on the battlefield as an effect instructs it to explore,
/// its last known information is used to determine which object explored and who
/// controlled it." A permanent with such an ability waiting, delayed or on the stack keeps that
/// information as it leaves (`stack::trigger`). One that left before a reflexive or delayed
/// ability was made to have it explore kept none, and is taken to be the resolving
/// controller's.
///
/// Effects that have its controller scry first do so before anything is revealed
/// ([`acting::scries_before_exploring`]), and an ability that triggers on exploring
/// ([`Act::ExploresLand`]) triggers once all of it is done.
pub fn explore<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    explorer: ObjectRef<L>,
) -> Flow {
    let player = if game.state.permanent(explorer).is_some() {
        game.state.controller(explorer.slot)
    } else {
        let row = game.state.last_known(explorer);
        row.map_or(resolution.controller(), |row| row.derived.controller)
    };
    for _ in 0..acting::explores(game, explorer, player)? {
        explore_once(game, resolution, explorer, player)?;
    }
    Ok(())
}

/// One explore of those that [`explore`] makes, with the scries that come before it. The effects
/// that double the explores apply first, so that each explore has its own scry: the order their
/// controller would choose (see CR 616.1).
fn explore_once<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    explorer: ObjectRef<L>,
    player: Seat,
) -> Flow {
    for (seat, n) in acting::scries_before_exploring(game, explorer, player)? {
        scry::scry(game, resolution, seat, n)?;
    }
    let top = game.state.library(player).last().copied();
    if let Some(slot) = top {
        reveal(game, player, slot);
        // A card in a library has its front face's characteristics (see CR 712.6a), and a
        // split card those of both halves (see CR 709.4c).
        if game
            .state
            .copiable(slot)
            .types(game.table)
            .contains(Types::LAND)
        {
            let card = game.state.object_ref(slot);
            zones::move_to_by(game, player, card, Zone::Hand, Reason::Effect)?;
            return explored(game, player, explorer, Act::ExploresLand);
        }
    }
    if let Some(permanent) = game.state().permanent(explorer) {
        // Exploring is an effect's instruction, so an effect puts the counter.
        counters::add(
            game,
            permanent,
            CounterKind::PlusOne,
            1.into(),
            Putter::effect(player),
        )?;
    }
    // The card is revealed, on top of the library: a yes puts it into the graveyard.
    let prompt = Prompt::new(Purpose::Explore)
        .count(1)
        .places(prompt::Place::Graveyard, prompt::Place::Top);
    if let Some(slot) = top
        && choices::yes_no(game, resolution, player, prompt, Bitboard::single(slot))?
    {
        let card = game.state.object_ref(slot);
        zones::move_to_by(game, player, card, Zone::Graveyard, Reason::Effect)?;
    }
    let act = if top.is_some() {
        Act::ExploresNonland
    } else {
        Act::ExploresNoCard
    };
    explored(game, player, explorer, act)
}

/// `explorer` has explored under the control of `player`, revealing what `act` says. One test in a
/// game whose cards listen for no act.
#[inline]
fn explored<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    explorer: ObjectRef<L>,
    act: Act,
) -> Flow {
    if game.table.listens_anywhere().hears(EventKind::Acted) {
        trigger::permanent_acted(game.state, game.table, player, act, explorer)?;
    }
    Ok(())
}

/// [`Effect::Explore`](vellum_card::Effect::Explore): "[Permanents] explore" (CR 701.44a),
/// each in the order they entered the battlefield. The outcome is the permanents that
/// explored. The ability's own permanent, or the one it triggered on, explores though it has left
/// (see CR 701.44c).
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
) -> Result<Outcome<L>, Stop> {
    let permanents = run.permanents(objects);
    if permanents.slots().is_empty()
        && let Some(object) = run.scene().departed_permanent(objects)
    {
        let (game, resolution) = run.resolving();
        explore(game, resolution, object)?;
    }
    let mut left = permanents;
    let mut explored = Bitboard::EMPTY;
    while let Some(object) = run.state().next_permanent(&mut left) {
        let mut remaining = run.state().multiplicity(object.slot());
        while remaining > 0 {
            let (game, resolution) = run.resolving();
            // Each token in a stack explores separately and may reveal a different card or
            // receive a +1/+1 counter (see CR 701.44a).
            let one = if remaining > 1 {
                let slot =
                    crate::zones::tokens::stack::split_one(game.state, game.sink, object.slot())?;
                game.state.object_ref(slot)
            } else {
                object.into()
            };
            explored.insert(one.slot);
            explore(game, resolution, one)?;
            remaining -= 1;
        }
    }
    Ok(Outcome::acted_on(run.state(), explored))
}
