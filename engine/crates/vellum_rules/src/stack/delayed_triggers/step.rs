//! Step-based delayed triggers and added-combat phase expiration.
//!
//! Implements: none. Part of `super` (see CR 603.7b, CR 614.10a).

use vellum_card::{Objects, Players};
use vellum_kernel::Number as _;
use vellum_kernel::stacks::TriggerBatch as _;

use crate::bitboard::Bitboard;
use crate::filter::is_for_team;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::stack::trigger;
use crate::state::{DelayedTrigger, PendingTrigger, State, TriggerInfo, TurnStep};
use crate::table::{Capability, GameTable};
use crate::zones::counters::put_with;

use super::source::end_unbound;
use super::{end_with_none_exiled, lasts_while_exiled, waits_for_your_turn};

/// Whether `d` is an ability of "that combat" ([`vellum_card::Trigger::beginning_of_that_combat`]).
fn waits_for_added_phase<L: Layout>(t: &GameTable, d: &DelayedTrigger<L>) -> bool {
    (trigger::ability(t, &d.of).trigger()).is_some_and(|trigger| trigger.that_phase)
}

/// Whether the phase an ability of "that combat" ([`vellum_card::Trigger::beginning_of_that_combat`])
/// waits for is still to come. The ability carries the number of the phase's first step.
fn phase_lies_ahead<L: Layout>(s: &State<L>, d: &DelayedTrigger<L>) -> bool {
    u32::try_from(d.info.amount.to_i64()).is_ok_and(|step| s.step_lies_ahead(step))
}

/// Drops each ability of "that combat" whose combat was skipped, as the turn is about to take its
/// next step: it was removed from the turn's plan and never began (see [CR 614.10a]).
///
/// [CR 614.10a]: https://yawgatog.com/resources/magic-rules/#R61410a
#[cold]
#[inline(never)]
pub(crate) fn drop_skipped_phases<L: Layout>(s: &mut State<L>, t: &GameTable) {
    let skipped: Vec<_> = (s.delayed().iter())
        .filter(|d| waits_for_added_phase(t, d) && !phase_lies_ahead(s, d))
        .copied()
        .collect();
    if !skipped.is_empty() {
        s.retain_delayed(|d| !skipped.contains(d));
    }
}

/// Fires the delayed triggers waiting for this step, each once (see [CR 603.7b]) "unless it has a
/// stated duration": "at the beginning of each combat this turn" waits on for the turn's next
/// combat, until [`super::expire`] ends it.
/// Each step occurrence has its own beginning event. A trigger created during one
/// occurrence can fire at the next occurrence of the same step.
///
/// [CR 603.7b]: https://yawgatog.com/resources/magic-rules/#R6037b
pub(crate) fn fire_step<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    step: TurnStep,
    active: Seat,
) -> Result<(), Full> {
    let turn = s.turn().number();
    if t.can(Capability::DelaysWhileExiled) {
        end_with_none_exiled(s, t);
        end_unbound(s, t);
    }
    // "For the rest of the game" is over once nothing is left that the ability could ever name.
    if t.can(Capability::LinksCountersPut) {
        let over: Vec<_> = (s.delayed().iter())
            .filter(|d| put_with::names_none_left(s, t, &d.of))
            .copied()
            .collect();
        s.retain_delayed(|d| !over.contains(d));
    }
    // "At the beginning of that player's next end step", said of the owner of the card an ability
    // carries: the others wait. A token has ceased to exist and has no owner, so its ability waits
    // for nobody.
    let waiting = s.delayed().iter().filter_map(|d| {
        let whose = trigger::ability(t, &d.of).trigger()?.whose;
        let object = d
            .info
            .object
            .filter(|_| whose == Players::OwnerOf(Objects::Carried))?;
        let owner = s.object(object.slot).owner()?;
        (owner != active).then_some(object.slot)
    });
    let others: Bitboard<L::Slot> = waiting.collect();
    // The combats still to come that abilities of "that combat" wait for.
    let later: Vec<L::Count> = (t
        .can(Capability::WaitsForAddedCombat)
        .then(|| s.delayed().iter()))
    .into_iter()
    .flatten()
    .filter(|d| waits_for_added_phase(t, d) && phase_lies_ahead(s, d))
    .map(|d| d.info.amount)
    .collect();
    let team = s.team(active);
    let due = |d: &DelayedTrigger<L>| match trigger::ability(t, &d.of).trigger() {
        Some(trigger) if trigger.delayed => {
            // "That combat" is the one beginning now once its first step has been taken from the
            // turn's plan: one that was skipped has no ability left ([`drop_skipped_phases`]).
            !(trigger.that_phase && later.contains(&d.info.amount))
                && d.turn.is_none_or(|due| {
                    turn == due.get() || (turn > due.get() && waits_for_your_turn(trigger))
                })
                && matches!(
                    vellum_kernel::listener::ClassifiedTrigger::classify(trigger.event),
                    Ok(vellum_kernel::listener::ClassifiedTrigger::Step(kind))
                        if trigger::begins(kind, step, || false)
                )
                && if trigger.waits_for_their_turn() {
                    // "That turn's end step": the turn that `begin_last_turn` marked, if it has begun.
                    d.turn.is_some()
                } else if trigger.whose == Players::ThatPlayer {
                    // "That player's next end step": the player it carries ([`super::grant`]).
                    active == d.info.player()
                } else if trigger.whose == Players::OwnerOf(Objects::Carried) {
                    (d.info.object).is_none_or(|carried| !others.contains(carried.slot))
                } else {
                    is_for_team(&trigger.whose, active, d.of.controller.seat(), team)
                }
        }
        _ => unreachable!("a delayed trigger's ability is a delayed one"),
    };
    let lasts = |d: &DelayedTrigger<L>| {
        (trigger::ability(t, &d.of).trigger()).is_some_and(|trigger| trigger.until.is_some())
    };
    // "At the beginning of each player's upkeep, that player returns one of the exiled cards they
    // own": the player whose step it is. The handle of a group takes the player's place, so what
    // reads such a group finds the active player instead (`Scene::event_player`).
    let info = |d: &DelayedTrigger<L>| {
        if !t.can(Capability::DelaysWhileExiled)
            || d.info.carries_group()
            || !lasts_while_exiled(t, &d.of)
        {
            d.info
        } else {
            TriggerInfo::new(d.info.object, active, d.info.amount)
        }
    };
    // See CR 603.4: "the ability checks whether the stated condition is true. The ability triggers
    // only if it is; otherwise it does nothing." The step it waited for has still begun, so one
    // with no stated duration is over (see CR 603.7b).
    let fails = |d: &&DelayedTrigger<L>| {
        let ability = trigger::ability(t, &d.of);
        ability.condition().is_some() && due(d) && {
            let pending = PendingTrigger {
                of: d.of,
                info: info(d),
                words: None,
                batch: L::Batch::ONE,
            };
            !crate::interpret::condition_holds(s, t, &pending, ability)
        }
    };
    let failed: Vec<_> = s.delayed().iter().filter(fails).copied().collect();
    if !failed.is_empty() {
        s.retain_delayed(|d| lasts(d) || !failed.contains(d));
    }
    s.fire_delayed_with(|d| (due(d) && !failed.contains(d)).then(|| info(d)), lasts)
}
