//! Restriction profiles at work (architecture §12.3, §15): where a [`Profile`], which is the
//! kernel's data (`vellum_kernel::profile`), stops a player in the game as it stands.
//! `crate::profile` re-exports these beside the kernel's types.
//!
//! Implements: none. Applies the player's stop settings.

use vellum_kernel::{StepPosition, StepTarget};

use crate::bitboard::Bitboard;
use crate::card::{CostAction, Measure, Part, Purpose};
use crate::casting::can_forecast;
use crate::casting::outlets::asks_to_give;
use crate::combat;
use crate::decision::{Candidates, Decision, DecisionKind};
use crate::ids::Seat;
use crate::layout::Layout;
use crate::mana::Paying;
use crate::observation::Observation;
use crate::profile::{Profile, StepStops, Stops};
use crate::replacement::event::EventKind;
use crate::state::{Pending, State, TurnStep, Zone};
use crate::table::{Capability, GameTable};
use crate::turn::any_attacking;
use vellum_card::TriggerEvent;

/// Whether `player`'s priority now is a decision, given they have a legal action: always
/// under the exact stops, and under the smart stops for a player in full control
/// ([`Profile::full_control`]), as a game of several humans holds one who is beside one who
/// is not.
pub fn stops_for<L: Layout>(profile: Profile, s: &State<L>, player: Seat) -> bool {
    match profile.stops {
        Stops::Exact | Stops::Forced => true,
        Stops::Smart if profile.full_control.contains(player) => true,
        Stops::Smart => {
            is_smart_stop(s, player, profile.step_stops(player))
                && !passes_quiet_main(profile, s, player)
        }
    }
}

/// Whether `player`'s priority now is in their upkeep while they can activate a forecast ability,
/// which they can do at no other time (see CR 702.57b). It is a decision even where their stops
/// pass the upkeep, since passing would draw their card and lose the chance.
#[inline]
pub(crate) fn may_forecast<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> bool {
    t.can(Capability::Forecasts)
        && s.turn().step() == TurnStep::Upkeep
        && s.turn().active() == player
        && can_forecast(s, t, player)
}

/// Whether `player` passes their postcombat main phase without being asked: their profile
/// says so ([`Profile::passes_quiet_main`]), and they passed their precombat main phase with
/// the stack empty, with no player acting and no creature attacking since
/// ([`crate::state::Turn::quiet_main`]).
fn passes_quiet_main<L: Layout>(profile: Profile, s: &State<L>, player: Seat) -> bool {
    let turn = s.turn();
    turn.step() == TurnStep::PostcombatMain
        && turn.active() == player
        && turn.quiet_main()
        && s.stack().is_empty()
        && profile.passes_quiet_main.contains(player)
}

/// Whether the player making this mana payment must confirm a lone plan.
pub(crate) fn asks_payment<L: Layout>(s: &State<L>, player: crate::ids::Seat) -> bool {
    s.profile().asks_payment.contains(s.decider(player))
}

/// Whether `d`, a decision with one candidate, is still asked: a target of a spell its
/// player casts or an ability they activate, while [`Profile::asks_targets`] names them,
/// or a costed mode or payment even when only one is available to the human. So is the only
/// card in hand to behold, as beholding it reveals it (see CR 701.4a); a lone permanent is not.
/// So is the only permanent a human can sacrifice for bargain or casualty, so that they see what they give
/// up before it is gone. A lone permanent, or one of several just alike, that a spell's printed
/// alternative cost returns is returned unasked, but a lone card in hand that such a cost
/// discards or exiles is asked for, as paying with it shows it. Any other sacrifice cost with one candidate is paid unasked, but a human is
/// asked for the first of "one or more" objects when several are left and all are just alike, since
/// they still choose how many ([`any_number_alike`]).
/// So is the only number of multikicker payments of a spell that must be kicked to be paid for,
/// so that a human sees the cost they add before it is paid.
/// So is a payment that only a mana ability whose controller chooses who gets its mana can pay
/// ([`asks_to_give`]), whoever plays.
/// A human also sees the first choice of a range when only one mode is legal.
/// The chooser shows why the other modes are unavailable (see [CR 700.2a]):
/// "If one of the modes would be illegal (due to an inability to choose legal
/// targets, for example), that mode can't be chosen."
///
/// [CR 700.2a]: https://yawgatog.com/resources/magic-rules/#R7002a
///
/// A triggered ability's lone target stays silent, as nothing can take it back
/// (see [CR 603.3d](https://yawgatog.com/resources/magic-rules/#R6033d)).
pub(crate) fn asks_lone<L: Layout>(s: &State<L>, t: &GameTable, d: &Decision<L>) -> bool {
    if asks_to_give(s, t, d) {
        return true;
    }
    let profile = s.profile();
    // No seat of a game between agents asks for any of these.
    if (profile.taps_mana)
        .union(profile.asks_payment)
        .union(profile.asks_targets)
        .is_empty()
    {
        return false;
    }
    asks_revealed_pick(s, d)
        || (profile.taps_mana.contains(d.player) && any_number_alike(s, t, d))
        || (profile.taps_mana.contains(d.player)
            && (d.prompt.purpose == Purpose::Waterbend
                || d.prompt.purpose == Purpose::ReturnToHandCost
                    && alternative_paid(s, t)
                        != Some((CostAction::ReturnToHand, Measure::Count(1)))
                || matches!(d.prompt.part, Part::CostedMode)
                || d.prompt.purpose == Purpose::Sacrifice
                    && matches!((s.pending(), s.stack().last()), (Pending::Casting(c), Some(entry))
                    if crate::casting::parts::pays_offered_sacrifice(s, t, entry, c))))
        || (profile.asks_payment.contains(s.decider(d.player))
            && d.kind == DecisionKind::PaymentPlan
            && d.prompt.purpose == Purpose::Mana)
        || d.prompt.purpose == Purpose::Modes
            && profile.asks_targets.contains(d.player)
            && d.prompt.most == d.prompt.count
            && s.stack()
                .last()
                .and_then(|entry| entry.ability_in(t))
                .and_then(|ability| Some((ability.modes()?, ability.escalation_part())))
                .is_some_and(|(modal, part)| {
                    !modal.spree
                        && modal.extra.is_none()
                        && modal.choose.is_range()
                        // Its caster may be able to pay for one mode alone.
                        && (d.prompt.count > 1 || modal.escalates() || part.is_some())
                })
        || d.prompt.purpose == Purpose::Multikicker && profile.asks_targets.contains(d.player)
        || (d.prompt.purpose == Purpose::Behold
            || matches!(d.prompt.purpose, Purpose::Discard | Purpose::ExileCost)
                && alternative_paid(s, t).is_some()
            || d.prompt.purpose == Purpose::Choose
                && crate::casting::objects_being_chosen(s, t).is_some())
            && profile.asks_targets.contains(d.player)
            && matches!(d.candidates, Candidates::Objects(able)
                if able.one_per_stack().sole().is_some_and(|slot| s.object(slot).zone() == Zone::Hand))
        // The only player who could help to pay, whom the caster still chooses to ask.
        || d.prompt.purpose == Purpose::AssistHelper && profile.asks_targets.contains(d.player)
        || d.kind == DecisionKind::Target
            && profile.asks_targets.contains(d.player)
            && (matches!(s.pending(), Pending::Casting(c) if !c.triggered())
                // A lone retarget is already answered inside the resolution. A paused
                // lone target here belongs to a cast asking under this stop setting.
                || matches!(s.pending(), Pending::Resolving(_)))
}

/// [`printed_alternative_paid`](crate::casting::parts::printed_alternative_paid) of the casting
/// that is being asked, if any.
fn alternative_paid<L: Layout>(s: &State<L>, t: &GameTable) -> Option<(CostAction, Measure)> {
    let (Pending::Casting(c), Some(entry)) = (s.pending(), s.stack().last()) else {
        return None;
    };
    crate::casting::parts::printed_alternative_paid(s, t, entry, c)
}

/// Whether `d` has one candidate only because the objects that could pay a cost of "one or more"
/// of them ([`Measure::AtLeast`]) are interchangeable, as three Grizzly Bears in a graveyard are.
fn any_number_alike<L: Layout>(s: &State<L>, t: &GameTable, d: &Decision<L>) -> bool {
    matches!(d.prompt.purpose, Purpose::ExileCost | Purpose::Sacrifice)
        && d.prompt.most > 1
        && crate::casting::chosen_cost_being_paid(s, t)
            .is_some_and(|(_, chosen, _)| matches!(chosen.measure, Measure::AtLeast(_)))
}

/// See CR 608.2d: "the player announces these while applying the effect." Keep the
/// opponent's revealed-card picker open for a human even if only one card remained.
pub(crate) fn asks_revealed_pick<L: Layout>(s: &State<L>, d: &Decision<L>) -> bool {
    d.prompt.purpose == Purpose::Choose
        && d.prompt.places == [vellum_card::Place::Hand, vellum_card::Place::Exile]
        && s.profile().asks_targets.contains(s.decider(d.player))
        && matches!(d.candidates, Candidates::Objects(able)
        if able.one_per_stack().sole().is_some_and(|slot| {
            let card = s.object(slot);
            card.zone() == Zone::Library && card.owner() != Some(d.player)
        }))
}

/// Whether `d`, a target of a triggered ability its controller is putting on the stack, is
/// answered for them with its first candidate because no answer can matter: the ability does
/// nothing unless they pay a mana cost as it resolves ([`vellum_card::Ability::rests_on`],
/// "you may pay {1}{C}. If you do, ..."), and they can't pay it now. A player who can't pay is
/// never asked to (see [CR 118.3]): "A player can't pay a cost without having the necessary
/// resources to pay it fully." The target is still chosen, as the rules require (see
/// [CR 603.3d]), and the ability resolves doing nothing. Only a player the profile hides
/// pointless choices from is spared it ([`Profile::hides_pointless`],
/// [`Profile::quiet_pointless`]); full control and the exact stops ask. A game with a card that
/// the choice could make trigger ([`ability_targets_heard`]: ward, say) or that hears a crime
/// always asks, since there the choice can matter.
///
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
/// [CR 603.3d]: https://yawgatog.com/resources/magic-rules/#R6033d
pub(crate) fn pointless_trigger_target<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    d: &Decision<L>,
) -> bool {
    if !matches!(d.kind, DecisionKind::Target | DecisionKind::TargetCount)
        || !matches!(s.pending(), Pending::Casting(c) if c.triggered())
    {
        return false;
    }
    let profile = s.profile();
    if !(profile.hides_pointless.contains(d.player) || profile.quiet_pointless.contains(d.player)) {
        return false;
    }
    let Some(cost) = s
        .stack()
        .last()
        .and_then(|entry| entry.ability_in(t))
        .and_then(vellum_card::Ability::rests_on)
    else {
        return false;
    };
    // X is chosen on resolution (see CR 107.3f). Test the minimum payment here,
    // keeping the printed symbols for mana restricted to costs with X or {C}.
    let paying = Paying::NOTHING
        .with_x(cost.x > 0)
        .with_colorless(crate::mana::has_colorless_symbol(&cost));
    !t.listens_anywhere().hears(EventKind::Crime)
        && (t.tally_place(crate::state::Count::Crimes, vellum_card::Span::ThisTurn)).is_none()
        && !ability_targets_heard::<L>(t)
        // A list too full to tell asks, as the rules do.
        && matches!(
            crate::casting::color_for_life::payable(s, t, d.player, cost.with_x(0), Bitboard::EMPTY, paying),
            Ok(false)
        )
}

/// Whether a card of the game has a triggered ability that a triggered ability's target can
/// make trigger: "whenever this becomes the target of a spell or ability" (ward among them), or
/// one a continuous effect grants. One that hears only spells, as Reality Smasher's does, can't
/// trigger then (see [CR 603.2e]): "Some trigger events use the word 'becomes' ... These
/// trigger only at the time the named event happens".
///
/// [CR 603.2e]: https://yawgatog.com/resources/magic-rules/#R6032e
fn ability_targets_heard<L: Layout>(t: &GameTable) -> bool {
    if !t.listens_anywhere().hears(EventKind::Targeted) {
        return false;
    }
    if t.listens_granted().hears(EventKind::Targeted) {
        return true;
    }
    t.indices::<L::Card>().any(|card| {
        t.def(card)
            .faces
            .iter()
            .flat_map(|face| face.abilities)
            .filter_map(vellum_card::Ability::trigger)
            .flat_map(vellum_card::Trigger::events)
            .any(|trigger| {
                matches!(
                    trigger.event,
                    TriggerEvent::BecomesTarget
                        | TriggerEvent::BecomesTargetOfSpellOrAbility
                        | TriggerEvent::BecomesTargetOfBackupAbility
                        | TriggerEvent::PlayerOrPermanentBecomesTargetOfAbility
                        | TriggerEvent::BecomesTargetOfAbilityOf(_)
                        | TriggerEvent::BecomeTargetOfActivatedAbility
                        | TriggerEvent::AbilityTargetingOnly
                        | TriggerEvent::YouBecomeTargetOfSpellOrAbility
                )
            })
    })
}

/// The smart stops (§15): "their own main phases, after attackers and after blockers are
/// declared, the opponent's end step, and whenever the stack is non-empty", with the steps
/// the player's `steps` name in place of those.
fn is_smart_stop<L: Layout>(s: &State<L>, player: Seat, steps: StepStops) -> bool {
    !s.stack().is_empty()
        || steps.stops_in(s.turn().step(), s.turn().active() == player, || {
            any_attacking(s)
        })
}

/// Where passing priority now takes the viewer, as the pass button says (decision D13).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NextStop {
    /// The top of the stack resolves.
    Resolve,
    /// Combat damage is dealt.
    CombatDamage,
    /// The viewer next gets priority, or declares attackers, in this step of the turn.
    Step(TurnStep, StepTarget),
    /// The turn ends.
    NextTurn,
}

/// Where passing priority now takes the viewer of `obs` under `stops`, if the other player
/// passes too: the resolution of the top of the stack; combat damage once blockers are
/// declared; under smart stops, the next step of the turn that is one of the viewer's `step_stops`
/// ([`is_smart_stop`]), counting the combat in which the viewer, as the active player, can
/// declare attackers; otherwise the next step.
pub fn next_stop<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    stops: Stops,
    step_stops: StepStops,
) -> NextStop {
    let s = obs.shown();
    if !s.stack().is_empty() {
        return NextStop::Resolve;
    }
    if combat_damage_is_next(s) {
        return NextStop::CombatDamage;
    }
    if stops != Stops::Smart {
        return s.later_steps(t.format()).next().map_or_else(
            || {
                NextStop::Step(
                    TurnStep::Untap,
                    StepTarget::Standard(StepPosition {
                        turn: s.turn().number() + 1,
                        ordinal: 1,
                    }),
                )
            },
            |(step, target)| NextStop::Step(step, target),
        );
    }
    next_step_stop(t, obs, step_stops, None)
}

/// Whether the next step is one in which combat damage is dealt: blockers are declared or
/// first-strike damage was dealt, a creature is still attacking, and no change to the turn puts
/// another step before the damage step.
fn combat_damage_is_next<L: Layout>(s: &State<L>) -> bool {
    any_attacking(s)
        && matches!(
            s.turn().step(),
            TurnStep::DeclareBlockers | TurnStep::FirstStrikeDamage
        )
        && (!s.has_turn_plan()
            || matches!(
                s.planned_next_step(),
                Some((TurnStep::FirstStrikeDamage | TurnStep::CombatDamage, false))
            ))
}

/// The next step of the turn after `after` that is one of the viewer's `steps` under the smart
/// stops with the stack empty, counting the combat in which the viewer, as the active player,
/// can declare attackers.
pub fn next_step_stop<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    steps: StepStops,
    after: Option<StepTarget>,
) -> NextStop {
    let s = obs.shown();
    let active = s.turn().active() == obs.viewer();
    let mut after = after;
    let mut attacking = any_attacking(s);
    // They are asked in the end step for a delayed ability they can still pay to stop.
    let asked_at_end = t.can(Capability::CancelableDelayed)
        && crate::game::cancel_delayed::ends_with_a_chance(s, t, obs.viewer());
    // A forecast ability they leave unused in this upkeep stops them in an additional one too.
    let forecasts = may_forecast(s, t, obs.viewer());
    for (step, target) in s.later_steps(t.format()) {
        let declares = step == TurnStep::BeginningOfCombat
            && active
            && combat::can_attack_in_later_combat(s, t);
        if step == TurnStep::BeginningOfCombat {
            attacking = declares;
        }
        if after.is_some() {
            if after == Some(target) {
                after = None;
            }
            continue;
        }
        if declares
            || steps.stops_in(step, active, || attacking)
            || asked_at_end && step == TurnStep::End
            || forecasts && step == TurnStep::Upkeep
        {
            return NextStop::Step(step, target);
        }
    }
    NextStop::NextTurn
}

/// Whether the defending player in the position `obs` shows has a creature that can block
/// now, so that declaring blockers would be a decision of theirs.
pub fn can_declare_blockers<L: Layout>(obs: Observation<'_, L>, t: &GameTable) -> bool {
    combat::can_declare_blockers(obs.shown(), t)
}
