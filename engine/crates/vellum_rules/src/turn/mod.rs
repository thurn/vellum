//! Turn structure: turns, steps and their turn-based actions (architecture §12.1).
//!
//! Implements: CR 103.8, CR 305.2, CR 500.2, CR 500.5, CR 500.6, CR 502.4, CR 504.1, CR 508.8, CR 703.4d, CR 703.4f

mod cleanup;
pub use cleanup::cleanup_discards;
pub(crate) use cleanup::{
    cleanup_discard, cleanup_discarder, finish_cleanup_before_turn, finish_discards,
    finish_planned_cleanup, finish_unplanned_cleanup, over_maximum,
};
pub(crate) mod day_night;
mod draw_step;
mod end;
pub(crate) use end::{end_the_combat_phase, end_the_turn};

pub mod paused_step;
pub(crate) mod second_main;
pub(crate) mod stops;
pub(crate) mod unspent;
mod untap;
pub(crate) mod untap_choice;
pub(crate) use untap::stays_tapped_instead;
pub(crate) mod untap_limit;
pub(crate) mod untap_type;

use vellum_kernel::format::FirstDraw;

use crate::bitboard::Bitboard;
use crate::combat;
use crate::continuous::{land_plays, layers, rule_change};
use crate::decision::{Opt, Outcome, StallReason};
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::Outcome as Instructed;
use crate::layout::{Layout, Queue};
use crate::replacement::event::{self, Event, ReplacementKind, Sink};
use crate::replacement::steps::{self, Skipped};
use crate::replacement::{self, turns};
use crate::state::{Continuous, Duration, ObjectRef, PausedRun, State, TurnStep, Zone, ZoneKey};
use crate::table::{Capability, GameTable};
use crate::zones::drawing;
use untap::untap;
use vellum_card::{Governed, RuleChange, TurnPhase};
use vellum_kernel::effects::Skip;
use vellum_kernel::mana_memory::Keeps;
use vellum_kernel::rule_changes::RuleKind;
use vellum_kernel::{Placement, TurnChange};

/// Whether any creature is attacking.
pub(crate) fn any_attacking<L: Layout>(s: &State<L>) -> bool {
    s.battlefield()
        .iter()
        .any(|&slot| s.object(slot).is_attacking())
}

/// Whether this combat has attackers, so its declare blockers and combat damage steps happen
/// ([CR 508.8]): "If no creatures are declared as attackers or put onto the battlefield
/// attacking, skip the declare blockers and combat damage steps."
///
/// [CR 508.8]: https://yawgatog.com/resources/magic-rules/#R5088
fn has_attackers<L: Layout>(s: &State<L>) -> bool {
    s.turn().attacked() || any_attacking(s)
}

/// Whether `step` happens only in a combat that has attackers ([`has_attackers`]).
fn needs_attackers(step: TurnStep) -> bool {
    matches!(
        step,
        TurnStep::DeclareBlockers | TurnStep::FirstStrikeDamage | TurnStep::CombatDamage
    )
}

/// Begins the next turn: the starting player's first, then alternating
/// ([CR 103.8](https://yawgatog.com/resources/magic-rules/#R1038)): "The starting player takes
/// their first turn."
pub fn begin_turn<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    if at_turn_limit(s) {
        s.end_game(Outcome::Stalled(StallReason::Turns));
        return Ok(());
    }
    if (t.replaces_any().replaces(ReplacementKind::BeginTurn) || s.has_skip_turn())
        && let Some(question) = turns::question(s, t)?
    {
        s.pause_run(
            Default::default(),
            Default::default(),
            question,
            PausedRun::TurnStart,
        );
        return Ok(());
    }
    take_turn(s, t, sink, &[])
}

/// Whether the game has had as many turns as its profile lets it, so no turn begins.
pub(crate) fn at_turn_limit<L: Layout>(s: &State<L>) -> bool {
    s.turns_for_limit() >= s.profile().limits.turns
}

/// Applies each recorded replacement of [`begin_turn`] before beginning the first unskipped
/// turn, when the replacements' choices are replayed ([`paused_step`]).
/// See [CR 614.10b]: "That action is considered to be the first thing that happens during the
/// next step, phase, or turn to actually occur." Keep the untaps in the order chosen and
/// perform them as the turn begins, before its untap step.
///
/// [CR 614.10b]: https://yawgatog.com/resources/magic-rules/#R61410b
fn replay_turn_replacements<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    let mut untaps = <L::Queue<_, 32>>::default();
    while let Some(choice) = turns::question(s, t)? {
        let answer = replacement::answer(s, sink, &choice)?;
        let Some(Opt::Object(slot)) = choice.candidates.option(answer) else {
            // The player declined, and another effect may still skip the turn.
            if turns::skip_extra_turn(s, t) || turns::skip_next_turn(s) {
                continue;
            }
            break;
        };
        untaps.push(s.object_ref(slot))?;
        s.skip_turn();
    }
    take_turn(s, t, sink, untaps.as_slice())
}

/// Begins a turn that survived its replacements, carrying out any actions they deferred
/// to this turn before its first step (see CR 614.10b).
fn take_turn<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    untaps: &[ObjectRef<L>],
) -> Result<(), Full> {
    if !s.delayed().is_empty() {
        crate::stack::delayed_triggers::end_turn(s, t);
    }
    // See CR 502.2: it is read of the turn that is ending, whose counts `begin_turn` clears.
    let day_night = if t.can(Capability::DayNight) {
        day_night::due(s, t)
    } else {
        None
    };
    let active = s.begin_turn(t)?;
    // See CR 611.2a: an effect lasts "as long as stated by the spell or ability creating it";
    // one that lasts until a player's next turn ends as that turn begins.
    // Where teams share their turns, it is the turn of each of them, those who have left included.
    let team = s.turn_team(active);
    for player in team.in_seat_order() {
        s.expire(Duration::until_your_next_turn(player));
        if !s.delayed().is_empty() {
            crate::stack::delayed_triggers::expire(s, t, Duration::until_your_next_turn(player));
            crate::stack::delayed_triggers::begin_last_turn(s, t, player);
        }
    }
    // See CR 514.2: "all 'until end of turn' and 'this turn' effects end" in the cleanup step.
    // An effect lasting until the end of this player's next turn now lasts until the end of
    // this one, and ends there.
    if !s.effects().is_empty() {
        for player in team.in_seat_order() {
            s.shorten(Duration::end_of_your_next_turn(player), Duration::EndOfTurn);
        }
        // "This turn and next turn" has one turn left, whoever takes it.
        if t.can(Capability::EndsWithNextTurn) {
            s.shorten(Duration::EndOfNextTurn, Duration::EndOfTurn);
        }
        // "Until end of combat on your next turn" lasts through this turn's combat phase.
        if t.can(Capability::EndsWithNextTurnsCombat) {
            for player in team.in_seat_order() {
                s.shorten(
                    Duration::through_next_turns_combat(player),
                    Duration::EndOfThisTurnsCombat,
                );
            }
        }
        // See CR 611.2a: a rule change for "that player's next turn" applies from here.
        for player in team.in_seat_order() {
            s.begin_awaited_turn(player);
        }
    }
    layers::refresh(s, t, sink)?;
    // Read once the effects that end as the turn begins have ended, and before the untap step.
    if t.can(Capability::BeganLife) || t.can(Capability::BeganUntappedLands) {
        s.note_turn_start(t);
    }
    // "Target creature attacks this planeswalker during its controller's next turn if able."
    if t.can(Capability::BoundDurations) {
        s.begin_controllers_turn();
    }
    // See CR 800.4c: a control-changing effect that ended may leave a permanent to a player
    // who has left the game.
    if s.has_departures() {
        crate::game::leave::exile_orphans(s, t, sink)?;
    }
    // See CR 302.6: the active player's permanents have now been under their control since their
    // most recent turn began.
    s.reset_permanents_for_turn(active);
    if !s.phased_out().is_empty() {
        s.reset_phased_out_for_turn(active);
    }
    for &object in untaps {
        let Some(permanent) = s.permanent(object) else {
            continue;
        };
        sink.enter_source(|| object);
        let result = event::untap(s, t, sink, permanent);
        sink.leave();
        result?;
    }
    if t.can(Capability::TurnStructure) {
        return begin_planned_turn(s, t, sink, day_night);
    }
    if let Some(to) = day_night {
        day_night::becomes(s, t, sink, to)?;
    }
    begin_step(s, t, sink, TurnStep::Untap)
}

/// Begins a step: its turn-based actions, then priority for the active player.
///
/// See [CR 117.3a](https://yawgatog.com/resources/magic-rules/#R1173a): "The active player
/// receives priority at the beginning of most steps and phases, after any turn-based actions
/// (such as drawing a card during the draw step; see rule 703) have been dealt with".
///
/// [CR 500.6](https://yawgatog.com/resources/magic-rules/#R5006): "When a phase or step
/// begins, any abilities that trigger 'at the beginning of' that phase or step trigger. They
/// are put on the stack the next time a player would receive priority."
pub fn begin_step<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    step: TurnStep,
) -> Result<(), Full> {
    enter_step(s, t, sink, step, None)?;
    step_actions(s, t, sink)
}

/// Begins `step`, up to its turn-based actions, once the effects that last until it have ended.
/// `skipped` is a step before it that its player skipped, and what follows that is done first.
#[inline]
fn enter_step<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    step: TurnStep,
    skipped: Option<Skipped<L>>,
) -> Result<(), Full> {
    if step == TurnStep::End {
        // See CR 611.2a: an effect lasting "until your next end step" ends as that player's
        // next end step begins. One created during that end step or the cleanup step lasts
        // until the following one.
        for player in s.turn_team(s.turn().active()).in_seat_order() {
            let ended = Duration::until_your_next_end_step(player);
            s.expire(ended);
            if !s.delayed().is_empty() {
                crate::stack::delayed_triggers::expire(s, t, ended);
            }
        }
        // One "until the next end step" ends as any player's does.
        if t.can(Capability::UntilNextEndStep) {
            s.expire(Duration::UntilNextEndStep);
        }
        layers::refresh(s, t, sink)?;
    }
    // See CR 611.2a: an effect lasting "until its controller's next untap step" ends as that
    // player's next untap step begins, before anything untaps. A skipped step never begins.
    if step == TurnStep::Untap && t.can(Capability::UntilNextUntapStep) {
        for player in s.turn_team(s.turn().active()).in_seat_order() {
            s.expire(Duration::until_next_untap_step(player));
        }
        layers::refresh(s, t, sink)?;
    }
    // See CR 611.2a: an effect lasting "until your next upkeep" ends as that player's next
    // upkeep begins, before what triggers then.
    if step == TurnStep::Upkeep && t.can(Capability::UntilYourNextUpkeep) {
        for player in s.turn_team(s.turn().active()).in_seat_order() {
            let ended = Duration::until_your_next_upkeep(player);
            s.expire(ended);
            // One "until the end of your next upkeep" has this step left. What the step's own
            // abilities start waits for the next one.
            s.shorten(
                Duration::end_of_your_next_upkeep(player),
                Duration::EndOfThisUpkeep,
            );
            if !s.delayed().is_empty() {
                crate::stack::delayed_triggers::expire(s, t, ended);
            }
        }
        layers::refresh(s, t, sink)?;
    }
    let began = s.begin_step(step);
    event::settle(s, t, sink, began)?;
    if let Some(skipped) = skipped {
        skipped.follow(s, t, sink)?;
    }
    Ok(())
}

/// Whether the starting player, or the starting team where teams share their turns ([CR 103.8b](https://yawgatog.com/resources/magic-rules/#R1038b)), skips their first draw step ([CR 103.8a](https://yawgatog.com/resources/magic-rules/#R1038a), [CR 103.8c](https://yawgatog.com/resources/magic-rules/#R1038c); see [CR 100.1a](https://yawgatog.com/resources/magic-rules/#R1001a)).
#[inline]
fn skips_first_draw<L: Layout>(s: &State<L>, t: &GameTable) -> bool {
    s.turn().is_starting_players_first_turn()
        && matches!(
            t.format().first_draw(s.starting_player_count()),
            FirstDraw::SkippedByStartingPlayer
        )
}

/// The turn-based actions of the step that has just begun, as the draw step's draw
/// ([CR 703.4d]): "Immediately after
/// the draw step begins, the active player draws a card."
///
/// [CR 703.4d]: https://yawgatog.com/resources/magic-rules/#R7034d
#[inline]
pub(crate) fn step_actions<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    let step = s.turn().step();
    match step {
        TurnStep::Untap => {
            // The step waits while the active player chooses what stays tapped.
            if untap(s, t, sink)? {
                return Ok(());
            }
            // CR 502.4: "No player receives priority during the untap step".
            return end_step(s, t, sink);
        }
        TurnStep::Draw => {
            if !skips_first_draw(s, t) || s.has_turn_plan() {
                // CR 504.1: "First, the active player draws a card." See CR 805.4b: "Each player
                // on a team draws a card during that team's draw step."
                for player in s.active_players().in_seat_order() {
                    // A replacement effect of a teammate's draw may have ended the game.
                    if s.shares_turns() && s.outcome().is_some() {
                        return Ok(());
                    }
                    drawing::draw(
                        &mut Game::new(s, t, sink),
                        player,
                        <L::Count as vellum_kernel::Number>::ONE,
                    )?;
                }
                if !t.rules_of(RuleKind::DrawsInOthersStep).is_empty() {
                    draw_step::others_draw(s, t, sink)?;
                }
            }
        }
        // CR 703.4f: "Immediately after a player’s precombat main phase begins, that player
        // puts a lore counter on each Saga enchantment they control with one or more chapter
        // abilities."
        TurnStep::PrecombatMain => {
            if t.can(Capability::Saga) {
                for player in s.active_players().in_seat_order() {
                    crate::saga::advance(s, t, sink, player)?;
                }
            }
            // See CR 703.4g: "Immediately after the action of placing lore counters has been
            // completed, if the active player controls any Attractions, that player rolls to visit
            // their Attractions."
            if t.has_attractions() {
                for player in s.active_players().in_seat_order() {
                    crate::zones::attractions::visit_as_main_phase_begins(s, t, sink, player)?;
                }
            }
        }
        // "That creature attacks during its controller's next combat phase if able."
        TurnStep::BeginningOfCombat => {
            if t.can(Capability::BoundDurations) {
                s.begin_awaited_combat();
            }
            if t.can(Capability::RemembersCombats) {
                s.begin_remembered_combat();
            }
            if t.can(Capability::WaitsForAddedCombat) {
                s.begin_added_combat();
            }
        }
        TurnStep::DeclareAttackers => {
            if t.can(Capability::BoundDurations) {
                s.settle_controllers_turn();
            }
            combat::attackable::note_possible_attackers(s, t)?;
            combat::begin_attackers(s, t);
        }
        TurnStep::DeclareBlockers => {
            s.begin_blockers_step();
            if !combat::blocks::random_piles::block(s, t, sink)? {
                combat::begin_blockers(s, t, sink)?;
            }
        }
        TurnStep::FirstStrikeDamage | TurnStep::CombatDamage => {
            combat::begin_damage(s, t, sink)?;
        }
        TurnStep::Cleanup => cleanup::cleanup(s, t, sink)?,
        TurnStep::Upkeep | TurnStep::EndOfCombat | TurnStep::PostcombatMain | TurnStep::End => {}
    }
    Ok(())
}

/// Ends the current step and begins the next.
///
/// [CR 500.2](https://yawgatog.com/resources/magic-rules/#R5002): "A phase or step in which
/// players receive priority ends when the stack is empty and all players pass in succession."
///
/// [CR 500.5](https://yawgatog.com/resources/magic-rules/#R5005): "As a step or phase ends ...
/// any unspent mana left in a player's mana pool empties."
pub fn end_step<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    if end_step_before_actions(s, t, sink)? {
        step_actions(s, t, sink)
    } else {
        begin_turn(s, t, sink)
    }
}

/// [`end_step`] up to the turn-based actions of the step it begins ([`step_actions`]).
/// Returns whether the caller still has step actions to run: otherwise no step is left in the
/// turn, and the caller begins the next one.
pub fn end_step_before_actions<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<bool, Full> {
    let mut next = next_step(s, t, sink)?;
    let mut skipped = None;
    if t.replaces_any().replaces(ReplacementKind::BeginStep) {
        while let Some(step) = next
            && let Some(following) = steps::ask(s, t, sink, step)?
        {
            skipped = Some(following);
            next = step_after_skipped(s, t, sink, step)?;
        }
    }
    let Some(next) = next else {
        return Ok(false);
    };
    enter_step(s, t, sink, next, skipped)?;
    Ok(true)
}

/// The step that begins next once `skipped`, the one after the step that has ended, is skipped.
#[cold]
#[inline(never)]
fn step_after_skipped<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    skipped: TurnStep,
) -> Result<Option<TurnStep>, Full> {
    if t.can(Capability::TurnStructure) {
        return advance_plan(s, t, sink);
    }
    debug_assert_eq!(skipped, TurnStep::Draw, "no other step may be skipped");
    Ok(Some(TurnStep::PrecombatMain))
}

/// Ends what lasts no longer than the upkeep step that is ending.
#[inline]
fn upkeep_ends<L: Layout>(s: &mut State<L>, t: &GameTable, sink: &mut Sink<L>) -> Result<(), Full> {
    // See CR 702.30a: echo asks whether a permanent came under its controller's control "since
    // the beginning of your last upkeep", which stops being so as their upkeep ends.
    if t.can(Capability::Echo) {
        // Mana that empties as the step ends may be what a static ability reads.
        layers::refresh(s, t, sink)?;
        crate::keywords::echo::upkeep_ends(s);
    }
    if t.can(Capability::AttackedOrBlockedSinceUpkeep) {
        for player in s.active_players().in_seat_order() {
            s.clear_attacked_or_blocked_since_upkeep(player);
        }
    }
    // An effect that lasts until the end of a player's next upkeep ends with this step (see
    // CR 611.2a).
    if t.can(Capability::UntilYourNextUpkeep) {
        s.expire(Duration::EndOfThisUpkeep);
        layers::refresh(s, t, sink)?;
    }
    Ok(())
}

/// Ends the current step, returning the step that begins next, if any remain this turn.
#[inline]
fn next_step<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<Option<TurnStep>, Full> {
    // Kept mana stays as some steps end: only a game whose cards make mana that remembers
    // has any.
    let keeps = if t.can(Capability::RemembersMana) {
        unspent::keeps(s.turn().step())
    } else {
        Keeps::default()
    };
    unspent::empty_pools(s, t, sink, keeps)?;
    if s.turn().step() == TurnStep::Upkeep {
        upkeep_ends(s, t, sink)?;
    }
    if t.can(Capability::InBlockSinceUpkeep) && s.turn().step() == TurnStep::Upkeep {
        for player in s.active_players().in_seat_order() {
            s.forget_blocks_before_upkeep(player);
        }
    }
    if t.can(Capability::TurnStructure) {
        let next = planned_next(s, t, sink)?;
        // A plan whose combat steps left are skipped leaves combat for the next phase.
        if keeps.combat && !next.is_some_and(combat::in_combat) {
            let left = Keeps {
                combat: false,
                turn: keeps.turn,
            };
            unspent::empty_pools(s, t, sink, left)?;
        }
        return Ok(next);
    }
    let next = match s.turn().step() {
        TurnStep::Untap => TurnStep::Upkeep,
        // CR 103.8a: "In a two-player game, the player who plays first skips the draw step
        // (see rule 504, 'Draw Step') of their first turn." No step begins, so no player
        // receives priority in it.
        TurnStep::Upkeep if skips_first_draw(s, t) => TurnStep::PrecombatMain,
        TurnStep::Upkeep => TurnStep::Draw,
        TurnStep::Draw => TurnStep::PrecombatMain,
        TurnStep::PrecombatMain => TurnStep::BeginningOfCombat,
        TurnStep::BeginningOfCombat => TurnStep::DeclareAttackers,
        TurnStep::DeclareAttackers if has_attackers(s) => TurnStep::DeclareBlockers,
        TurnStep::DeclareAttackers | TurnStep::CombatDamage => TurnStep::EndOfCombat,
        TurnStep::DeclareBlockers => {
            layers::refresh(s, t, sink)?;
            if combat::first_strike_step(s) {
                TurnStep::FirstStrikeDamage
            } else {
                TurnStep::CombatDamage
            }
        }
        TurnStep::FirstStrikeDamage => TurnStep::CombatDamage,
        TurnStep::EndOfCombat => {
            end::combat_ends(s, t, sink)?;
            TurnStep::PostcombatMain
        }
        TurnStep::PostcombatMain => TurnStep::End,
        // See CR 514.3a: once players pass with an empty stack in a cleanup step where they
        // received priority, "another cleanup step begins."
        TurnStep::End => {
            s.reset_cleanup();
            TurnStep::Cleanup
        }
        TurnStep::Cleanup => {
            s.repeat_cleanup();
            TurnStep::Cleanup
        }
    };
    Ok(Some(next))
}

/// Begins a turn whose steps can change. The starting player's first draw step is skipped
/// (see [CR 103.8a]: "the player who plays first skips the draw step").
///
/// `day_night` is what the untap step makes it. A skipped untap step drops it (see CR 614.10a).
///
/// [CR 103.8a]: https://yawgatog.com/resources/magic-rules/#R1038a
#[cold]
#[inline(never)]
fn begin_planned_turn<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    day_night: Option<vellum_kernel::DayNight>,
) -> Result<(), Full> {
    s.plan_turn(t.format())?;
    if skips_first_draw(s, t) {
        let _skipped = s.remove_step(TurnStep::Draw);
    }
    let step = advance_plan(s, t, sink)?.expect("a new turn has a step");
    if step == TurnStep::Untap
        && let Some(to) = day_night
    {
        day_night::becomes(s, t, sink, to)?;
    }
    begin_step(s, t, sink, step)
}

/// Applies conditional combat steps within the current phase and advances the plan: a combat
/// without attackers skips the steps that need them ([`has_attackers`]), and a first-strike
/// damage step happens only when a creature would deal damage in it (see [CR 510.4]): "the
/// only creatures that assign combat damage in that step are those with first strike or double
/// strike".
///
/// [CR 510.4]: https://yawgatog.com/resources/magic-rules/#R5104
#[cold]
#[inline(never)]
fn planned_next<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<Option<TurnStep>, Full> {
    if !s.has_turn_plan() {
        s.plan_from_current_step(t)?;
    }
    let step = s.turn().step();
    if step == TurnStep::Cleanup {
        if matches!(s.planned_next_step(), Some((TurnStep::Cleanup, _))) {
            return Ok(s.take_planned_step(t));
        }
        s.repeat_cleanup();
        return Ok(Some(TurnStep::Cleanup));
    }
    advance_plan(s, t, sink)
}

/// Finds the next step allowed by the plan and the combat rules.
fn advance_plan<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<Option<TurnStep>, Full> {
    let mut still_in_combat = combat::in_combat(s.turn().step());
    while let Some((next, starts_phase)) = s.planned_next_step() {
        if still_in_combat && starts_phase {
            end::combat_ends(s, t, sink)?;
            still_in_combat = false;
        }
        // A phase that a rule change skips never comes, so an effect on the player's next one
        // still waits (see CR 614.10a).
        let phase = TurnPhase::of(next);
        if starts_phase
            && (rule_change::skips(
                s,
                t,
                sink,
                &|what| matches!(what, Governed::TakePhase(of) if of == phase),
            )? || s.skip_next(Skip::Phase(phase)))
        {
            let _skipped = s.remove_phase(phase);
            // A rule for that phase alone never comes into force.
            s.end_phase_rules();
            continue;
        }
        let mut skip = needs_attackers(next) && !has_attackers(s);
        if next == TurnStep::FirstStrikeDamage && !skip {
            layers::refresh(s, t, sink)?;
            skip = !combat::first_strike_step(s);
        }
        // A step that a rule change skips never comes, so an effect on the player's next one
        // still waits (see CR 614.10a).
        let skipped = |what| matches!(what, Governed::TakeStep(at) if at == next);
        if !skip && !rule_change::skips(s, t, sink, &skipped)? && !s.skip_next(Skip::Step(next)) {
            if t.can(Capability::WaitsForAddedCombat) {
                crate::stack::delayed_triggers::drop_skipped_phases(s, t);
                s.end_skipped_combats();
            }
            return Ok(s.take_planned_step(t));
        }
        let _skipped = s.remove_step(next);
    }
    if still_in_combat {
        end::combat_ends(s, t, sink)?;
    }
    Ok(None)
}

/// Adds the step immediately after the one being played (see [CR 500.9]):
/// "Some effects can add steps to a phase. They do this by adding the steps
/// directly after a specified step or directly before a specified step."
///
/// [CR 500.9]: https://yawgatog.com/resources/magic-rules/#R5009
pub(crate) fn additional_step<L: Layout>(
    game: &mut Game<'_, L>,
    step: TurnStep,
) -> Result<Instructed<L>, Full> {
    let current = game.state.turn().step();
    let phase = TurnPhase::of(current);
    if !game.state.has_turn_plan() || phase == TurnPhase::Main || phase != TurnPhase::of(step) {
        return Ok(Instructed::NOTHING);
    }
    game.insert_step(current, Placement::After, step)?;
    Instructed::of(Bitboard::EMPTY, 1)
}

/// Adds the named phases after the current phase (see [CR 500.8]): "They do this by adding
/// the phases directly after the specified phase." If the current phase does not match the
/// instruction's anchor, there is no specified phase to add them after. `only` is a rule change
/// that lasts for the first of them, for `player`, whose spell or ability `source` is: "Only
/// land creatures can attack during that combat phase."
///
/// [CR 500.8]: https://yawgatog.com/resources/magic-rules/#R5008
pub(crate) fn additional_phases<L: Layout>(
    game: &mut Game<'_, L>,
    (source, player): (L::Card, Seat),
    after: TurnPhase,
    phases: &[TurnPhase],
    only: Option<&'static RuleChange>,
) -> Result<Instructed<L>, Full> {
    if !game.state.has_turn_plan() {
        if phases.is_empty() || TurnPhase::of(game.state.turn().step()) != after {
            return Ok(Instructed::NOTHING);
        }
        game.state.plan_from_current_step(game.table)?;
    }
    let Some(first) = game.state.insert_phases_after_current(after, phases)? else {
        return Ok(Instructed::NOTHING);
    };
    if let Some(rule) = only.and_then(|rule| game.table.rule_id(rule)) {
        let restriction = Continuous::InPhase(player, rule, first);
        (game.state).start_effect(source, restriction, Duration::EndOfTurn)?;
    }
    for &phase in phases {
        game.sink
            .note(Event::TurnPlanChanged(TurnChange::InsertPhase(phase)));
    }
    Instructed::of(
        Bitboard::EMPTY,
        u32::try_from(phases.len()).expect("the turn plan fits in a u32"),
    )
}

/// "You get [count] additional [step]s after this phase", said by a spell or ability `player`
/// controls ([`State::insert_step_phases_after_current`]). It adds none to another player's turn
/// (see CR 500.10a).
#[cold]
#[inline(never)]
pub(crate) fn additional_step_phases<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    step: TurnStep,
    count: L::Count,
) -> Result<Instructed<L>, Full> {
    use vellum_kernel::UnsignedNumber as _;
    let steps = u16::try_from(count.to_u64()).map_err(|_| Full::here())?;
    if steps == 0 || !game.state.is_active(player) {
        return Ok(Instructed::NOTHING);
    }
    if !game.state.has_turn_plan() {
        game.state.plan_from_current_step(game.table)?;
    }
    game.state.insert_step_phases_after_current(step, steps)?;
    for _ in 0..steps {
        game.sink
            .note(Event::TurnPlanChanged(TurnChange::InsertStep(step)));
    }
    Instructed::of(Bitboard::EMPTY, steps.into())
}

/// Whether a player may play a land now.
///
/// See [CR 305.1](https://yawgatog.com/resources/magic-rules/#R3051): "A player who has priority
/// may play a land card from their hand during a main phase of their turn when the stack is
/// empty."
///
/// [CR 305.2](https://yawgatog.com/resources/magic-rules/#R3052): "A player can normally play
/// one land during their turn; however, continuous effects may increase this number."
/// [CR 305.2a](https://yawgatog.com/resources/magic-rules/#R3052a): "If the number of lands the
/// player can play is greater, the play is legal." The number they can play is the format's and
/// any extra land plays in force for them ([`land_plays::land_plays`]).
pub(crate) fn may_play_land<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> bool {
    land_play_timing(s, player)
        && u32::from(s.player(player).lands_played()) < land_plays::land_plays(s, t, player)
}

/// The main-phase and empty-stack requirements of [`may_play_land`]. Where teams share their turns
/// each active player may (see [CR 805.4c]): "Each player on a team may play a land during each of
/// that team’s turns."
///
/// [CR 805.4c]: https://yawgatog.com/resources/magic-rules/#R8054c
#[inline]
pub(crate) fn land_play_timing<L: Layout>(s: &State<L>, player: Seat) -> bool {
    s.is_active(player)
        && matches!(
            s.turn().step(),
            TurnStep::PrecombatMain | TurnStep::PostcombatMain
        )
        && s.stack().is_empty()
}

/// The cards in a player's hand.
pub(crate) fn hand<L: Layout>(s: &State<L>, player: Seat) -> Bitboard<L::Slot> {
    s.zone(ZoneKey::Of(player, Zone::Hand))
}
