//! Ending the turn or the combat phase during resolution, and what ends with combat.
//!
//! Implements: CR 725.1, CR 725.2

use crate::card::{Flow, Stop};
use crate::continuous::arrival_timestamps;
use crate::continuous::layers;
use crate::decision::Opt;
use crate::fixed::Full;
use crate::game::Game;
use crate::layout::{Layout, Queue as _};
use crate::replacement::event::{self, Cause, Entry, Reason, Sink};
use crate::resolution::Resolution;
use crate::state::TurnStep;
use crate::state::{Duration, Pending, State, Zone};
use crate::table::{Capability, GameTable};
use crate::zones::piles;
use crate::zones::tokens::answered;
use crate::{combat, sba};
use vellum_card::TurnPhase;
use vellum_kernel::mana_memory::Keeps;

/// The combat phase ends: every creature is removed from combat (see [CR 511.3]): "As soon as
/// the end of combat step ends, all creatures, battles, and planeswalkers are removed from
/// combat." Effects that last until end of combat end with it ([CR 500.5a]): "Effects that
/// last 'until end of combat' expire at the end of the combat phase, not at the beginning of
/// the end of combat step." The phase ends this way too when its remaining steps are skipped
/// or the turn ends early, so those effects never outlast it.
///
/// [CR 511.3]: https://yawgatog.com/resources/magic-rules/#R5113
/// [CR 500.5a]: https://yawgatog.com/resources/magic-rules/#R5005a
pub(super) fn combat_ends<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    s.end_combat();
    s.forget_combat_attackers(t);
    if !s.delayed().is_empty() {
        crate::stack::delayed_triggers::expire(s, t, Duration::EndOfCombat);
    }
    if t.can(Capability::BoundDurations) {
        s.expire(Duration::EndOfCombat);
        s.end_phase_rules();
        layers::refresh(s, t, sink)?;
    }
    if t.can(Capability::EndsWithNextTurnsCombat) {
        s.expire(Duration::EndOfThisTurnsCombat);
        layers::refresh(s, t, sink)?;
    }
    Ok(())
}

/// Ends the turn as part of the current resolution. If state-based actions need a
/// choice, the resolution replays with that answer before it can enter cleanup.
///
/// Under [CR 725.1a], "those abilities cease to exist." This applies to triggers waiting when
/// the process starts, so triggers from the exile and state-based actions can still wait
/// for cleanup ([CR 725.1f]: "those abilities are put onto the stack during the cleanup step").
///
/// [CR 725.1a]: https://yawgatog.com/resources/magic-rules/#R7251a
/// [CR 725.1f]: https://yawgatog.com/resources/magic-rules/#R7251f
#[cold]
pub(crate) fn end_the_turn<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
) -> Flow {
    game.state.discard_waiting_triggers();
    exile_stack(game)?;
    game.sink.enter(|_| Cause::Rules);
    let result = cleanup(game, resolution);
    game.sink.leave();
    result
}

/// Ends the combat phase as part of the current resolution, as [`end_the_turn`] ends the turn: the
/// waiting triggers go and the stack is exiled, state-based actions are checked, and then the game
/// goes to the next phase. Whether it did ([CR 725.2g]): "If an effect attempts to end the combat
/// phase at any time that’s not a combat phase, nothing happens."
///
/// [CR 725.2g]: https://yawgatog.com/resources/magic-rules/#R7252g
#[cold]
pub(crate) fn end_the_combat_phase<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
) -> Result<bool, Stop> {
    if TurnPhase::of(game.state.turn().step()) != TurnPhase::Combat {
        return Ok(false);
    }
    game.state.discard_waiting_triggers();
    exile_stack(game)?;
    game.sink.enter(|_| Cause::Rules);
    let result = next_phase(game, resolution);
    game.sink.leave();
    result.map(|()| true)
}

/// Checks state-based actions and leaves combat for the next phase ([CR 725.2d]): "Remove all
/// creatures and planeswalkers from combat. Effects that last “until end of combat” expire. The
/// game skips straight to the next phase, usually the postcombat main phase; skip any steps between
/// this step and that phase." With the end of combat step skipped, nothing triggers at it
/// ([CR 725.2e]). What triggered meanwhile goes on the stack in the next phase ([CR 725.2f]).
///
/// [CR 725.2d]: https://yawgatog.com/resources/magic-rules/#R7252d
/// [CR 725.2e]: https://yawgatog.com/resources/magic-rules/#R7252e
/// [CR 725.2f]: https://yawgatog.com/resources/magic-rules/#R7252f
fn next_phase<L: Layout>(game: &mut Game<'_, L>, resolution: &mut Resolution<'_, L>) -> Flow {
    state_based_actions(game, resolution)?;
    if game.state.outcome().is_some() {
        return Ok(());
    }
    game.state.forget_last_known();
    if !game.state.has_turn_plan() {
        game.state.plan_from_current_step(game.table)?;
    }
    while let Some((step, false)) = game.state.planned_next_step() {
        game.remove_step(step);
    }
    // The step that ends here is the phase's last now, so combat ends with it. A plan ends combat
    // only once attackers may have been declared, and effects may last until its end before that.
    if !combat::in_combat(game.state.turn().step()) {
        combat_ends(game.state, game.table, game.sink)?;
    }
    super::end_step(game.state, game.table, game.sink)?;
    Ok(())
}

/// [CR 725.1b] says to "Exile every object on the stack, including the object that’s resolving."
/// The stack zone still holds the resolving spell's object even though the replay
/// transaction has taken its entry. Abilities have only stack entries, so removing
/// those entries is enough.
///
/// The entries' departures are reported before the spells move, because they name the
/// resolving spell as their cause and a reader of the events must still find it on the stack.
/// That spell can be a copy, which is gone after the move
/// (see [CR 707.10a](https://yawgatog.com/resources/magic-rules/#R70710a)): "If a copy of a
/// spell is in a zone other than the stack, it ceases to exist."
///
/// [CR 725.1b]: https://yawgatog.com/resources/magic-rules/#R7251b
fn exile_stack<L: Layout>(game: &mut Game<'_, L>) -> Result<(), Full> {
    let s = &mut *game.state;
    let entries = s.stack().len();
    while s.take_top_of_stack().is_some() {}
    for place in (0..entries).rev() {
        game.sink.departed(|| place);
    }
    let spells = s.in_zone(Zone::Stack);
    if !spells.is_empty() {
        event::move_batch(
            s,
            game.table,
            game.sink,
            spells,
            Zone::Exile,
            Reason::Exile,
            Entry::default(),
        )?;
    }
    game.sink.resolved();
    s.settle_captured_words();
    Ok(())
}

/// Under [CR 725.1c], "Check state-based actions. No player gets priority, and no triggered
/// abilities are put onto the stack." They are checked until none applies or the game is over.
///
/// [CR 725.1c]: https://yawgatog.com/resources/magic-rules/#R7251c
fn state_based_actions<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
) -> Flow {
    loop {
        // A state-based action can return multiple permanents whose timestamp order matters.
        while let Pending::OrderEntered { group } = *game.state.pending() {
            let decision = arrival_timestamps::decision(game.state, group);
            let chosen = resolution.answer(game, &decision)?;
            let permanent = decision
                .candidates
                .object(chosen)
                .expect("a permanent to order");
            arrival_timestamps::pick(game.state, group, permanent)?;
        }
        // A creature that died with lethal damage can be a merged or melded permanent whose
        // cards its owner arranges in the graveyard.
        while let Pending::ArrangePiles { group } = *game.state.pending() {
            let decision = piles::decision(game.state, group);
            let chosen = resolution.answer(game, &decision)?;
            let card = decision
                .candidates
                .object(chosen)
                .expect("a card to arrange");
            piles::pick(game.state, group, card)?;
        }
        if !sba::check(game.state, game.table, game.sink)? {
            return Ok(());
        }
        if game.state.outcome().is_some() {
            return Ok(());
        }
        while let Pending::ReplaceDestruction { chosen } = game.state.pending() {
            let chosen = chosen.clone();
            let chosen = chosen.as_slice();
            let decision = sba::replaced::decision(game.state, game.table, chosen)?;
            let answer = resolution.answer(game, &decision)?;
            let option = answered::option(game.state, game.sink, &decision, answer)?;
            sba::replaced::answer(game.state, game.table, game.sink, chosen, Some(option))?;
            if game.state.outcome().is_some() {
                return Ok(());
            }
        }
        if let Pending::LegendRule { mut kept } = *game.state.pending() {
            while let Some(decision) = sba::legend_decision(game.state, game.table, kept) {
                let chosen = resolution.answer(game, &decision)?;
                let one = answered::object(game.state, game.sink, &decision, chosen)?;
                kept.insert(one.expect("a legend to keep"));
            }
            sba::apply_legend_rule(game.state, game.table, game.sink, kept)?;
        }
        if let Pending::ChooseProtector { battle } = *game.state.pending() {
            let decision = combat::battles::decision(game.state, game.table, battle)?;
            let chosen = resolution.answer(game, &decision)?;
            combat::battles::answer(game.state, battle, decision.candidates.option(chosen))?;
        }
        if let Pending::ChooseSector { creature } = *game.state.pending() {
            let decision = sba::sectors::decision(game.state, creature)?;
            let chosen = resolution.answer(game, &decision)?;
            sba::sectors::answer(game.state, creature, decision.candidates.option(chosen))?;
        }
        while let Pending::CommandZone { chosen } = *game.state.pending() {
            let decision = crate::zones::command::decision(game.state)?;
            let yes = decision
                .candidates
                .option(resolution.answer(game, &decision)?)
                == Some(Opt::Yes);
            let slot = game
                .state
                .each_token(decision.about)
                .sole()
                .expect("the commander asked about");
            crate::zones::command::answer(game.state, game.table, game.sink, chosen, slot, yes)?;
        }
    }
}

/// When the checks of [`state_based_actions`] finish, [CR 725.1d] says to
/// "remove all creatures and planeswalkers from combat" and skip to cleanup. This
/// skips any end step still ahead and repeats cleanup if it is already in progress.
///
/// [CR 725.1d]: https://yawgatog.com/resources/magic-rules/#R7251d
fn cleanup<L: Layout>(game: &mut Game<'_, L>, resolution: &mut Resolution<'_, L>) -> Flow {
    state_based_actions(game, resolution)?;
    if game.state.outcome().is_some() {
        return Ok(());
    }
    let s = &mut *game.state;
    s.forget_last_known();
    if combat::in_combat(s.turn().step()) {
        combat_ends(s, game.table, game.sink)?;
    }
    if s.turn().step() == TurnStep::Upkeep {
        super::upkeep_ends(s, game.table, game.sink)?;
    }
    if !s.has_turn_plan() {
        s.plan_from_current_step(game.table)?;
    }
    game.cut_to_cleanup()?;
    let s = &mut *game.state;
    // Mana kept until end of turn lasts into the cleanup step this skips to (see CR 500.5),
    // unless the turn is ended during one.
    let keeps = Keeps {
        combat: false,
        turn: s.turn().step() != TurnStep::Cleanup,
    };
    super::unspent::empty_pools(s, game.table, game.sink, keeps)?;
    let step = s.take_planned_step(game.table).expect("the cleanup step");
    debug_assert_eq!(step, TurnStep::Cleanup);
    super::begin_step(s, game.table, game.sink, step)?;
    Ok(())
}
