//! Ending the turn during resolution, and ending combat.
//!
//! Implements: CR 725.1

use crate::card::Flow;
use crate::continuous::arrival_timestamps;
use crate::continuous::layers;
use crate::decision::Opt;
use crate::fixed::Full;
use crate::game::Game;
use crate::layout::Layout;
use crate::replacement::event::{self, Cause, Entry, Reason, Sink};
use crate::resolution::Resolution;
use crate::state::TurnStep;
use crate::state::{Duration, Pending, State, Zone};
use crate::table::{Capability, GameTable};
use crate::zones::piles;
use crate::{combat, sba};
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
    if t.can(Capability::BoundDurations) {
        s.expire(Duration::EndOfCombat);
        s.end_phase_rules();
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
/// abilities are put onto the stack." When the checks finish, [CR 725.1d] says to
/// "remove all creatures and planeswalkers from combat" and skip to cleanup. This
/// skips any end step still ahead and repeats cleanup if it is already in progress.
///
/// [CR 725.1c]: https://yawgatog.com/resources/magic-rules/#R7251c
/// [CR 725.1d]: https://yawgatog.com/resources/magic-rules/#R7251d
fn cleanup<L: Layout>(game: &mut Game<'_, L>, resolution: &mut Resolution<'_, L>) -> Flow {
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
            break;
        }
        if game.state.outcome().is_some() {
            return Ok(());
        }
        while let Pending::ReplaceDestruction { chosen } = *game.state.pending() {
            let decision = sba::replaced::decision(game.state, game.table, chosen)?;
            let option = (decision.candidates).option(resolution.answer(game, &decision)?);
            sba::replaced::answer(game.state, game.table, game.sink, chosen, option)?;
            if game.state.outcome().is_some() {
                return Ok(());
            }
        }
        if let Pending::LegendRule { mut kept } = *game.state.pending() {
            while let Some(decision) = sba::legend_decision(game.state, game.table, kept) {
                let chosen = resolution.answer(game, &decision)?;
                kept.insert(
                    decision
                        .candidates
                        .object(chosen)
                        .expect("a legend to keep"),
                );
            }
            sba::apply_legend_rule(game.state, game.table, game.sink, kept)?;
        }
        if let Pending::ChooseProtector { battle } = *game.state.pending() {
            let decision = combat::battles::decision(game.state, game.table, battle)?;
            let chosen = resolution.answer(game, &decision)?;
            combat::battles::answer(game.state, battle, decision.candidates.option(chosen))?;
        }
        while let Pending::CommandZone { chosen } = *game.state.pending() {
            let decision = crate::zones::command::decision(game.state)?;
            let yes = decision
                .candidates
                .option(resolution.answer(game, &decision)?)
                == Some(Opt::Yes);
            let slot = decision.about.sole().expect("the commander asked about");
            crate::zones::command::answer(game.state, game.table, game.sink, chosen, slot, yes)?;
        }
    }

    let s = &mut *game.state;
    s.forget_last_known();
    if combat::in_combat(s.turn().step()) {
        combat_ends(s, game.table, game.sink)?;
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
