//! The priority actions on one object and the first check each fails.
//!
//! Implements: none. Shares the casting, activation and land checks with priority.

use super::{Situation, activation, cast_sources, refusal, split_second};
use crate::card::{Ability, AbilityKind, ObjectAbility, Types};
use crate::casting::land::face::{land_face, only_prohibited_names};
use crate::continuous::rule_change;
use crate::decision::{OPTIONS, Opt, Refusal};
use crate::engine::{interchangeable, playable_lands};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::mana;
use crate::state::{Pending, State, Zone};
use crate::table::GameTable;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Action {
    Cast,
    PlayLand,
    Activate(ObjectAbility),
    IntrinsicMana,
}

/// The check that stopped the action, before any profile hides legal options.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Failure {
    Priority,
    Timing,
    LandPlayed,
    Mana,
    Cost,
    Target,
    Zone,
    Controller,
    RuleChange,
    SplitSecond,
    Limit,
    Tapped,
    SummoningSickness,
}

fn failed<L: Layout>(reason: Refusal<L>) -> Failure {
    match reason {
        Refusal::Timing { by: None } => Failure::Timing,
        Refusal::Timing { by: Some(_) } => Failure::RuleChange,
        Refusal::LandPlayed => Failure::LandPlayed,
        Refusal::Mana => Failure::Mana,
        Refusal::Cost => Failure::Cost,
        Refusal::Target => Failure::Target,
        Refusal::Tapped => Failure::Tapped,
        Refusal::SummoningSickness => Failure::SummoningSickness,
        Refusal::CantAttack { .. } | Refusal::CantBlock { .. } | Refusal::DefenderNeeds(_) => {
            unreachable!("combat refusal")
        }
    }
}

/// Explains the actions available to the priority holder. See [CR 117.1]:
/// "The player with priority may cast spells, activate abilities, and take special
/// actions." A cast succeeds if any face and set of costs succeeds. Otherwise the
/// explanation uses the first failure of the way that got furthest, as for a click.
///
/// See [CR 601.3]: "A player can begin to cast a spell only if a rule or effect allows
/// that player to cast it and no rule or effect prohibits that player from casting it."
/// See [CR 602.5]: "A player can't begin to activate an ability that's prohibited from
/// being activated." See [CR 305.1]: "A player who has priority may play a land card
/// from their hand during a main phase of their turn when the stack is empty."
///
/// [CR 117.1]: https://yawgatog.com/resources/magic-rules/#R1171
/// [CR 601.3]: https://yawgatog.com/resources/magic-rules/#R6013
/// [CR 602.5]: https://yawgatog.com/resources/magic-rules/#R6025
/// [CR 305.1]: https://yawgatog.com/resources/magic-rules/#R3051
pub fn why<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> Result<Vec<(Action, Option<Failure>)>, Full> {
    let player = s.turn().priority();
    let now = Situation::<L>::of(player);
    let mut actions = Vec::new();
    let no_priority = (s.outcome().is_some()
        || !matches!(s.pending(), Pending::None)
        || crate::stack::trigger::next_to_stack(s, t).is_some())
    .then_some(Failure::Priority);
    let locked = split_second::locks(s, t).then_some(Failure::SplitSecond);
    let object = s.object(slot);
    // See CR 702.26b. A phased-out permanent is treated as though it does not exist.
    if object.zone() == Zone::Battlefield && !object.on_battlefield() {
        return Ok(actions);
    }
    if !matches!(object.zone(), Zone::Battlefield | Zone::Stack) {
        let prepared = s.prepare_spells_for(player).contains(slot);
        if prepared
            || s.card_def(t, slot).is_some_and(|def| {
                def.faces
                    .iter()
                    .any(|f| f.playable() && !f.types.intersects(Types::LAND))
            })
        {
            let problem = if let Some(reason) = no_priority.or(locked) {
                Some(reason)
            } else if !prepared && !cast_sources(s, t, player).contains(slot) {
                Some(Failure::Zone)
            } else {
                let mut prohibited = false;
                let reason = refusal::cast(s, t, &now, slot, None, &mut prohibited)?.map(failed);
                if prohibited && reason == Some(Failure::Timing) {
                    Some(Failure::RuleChange)
                } else {
                    reason
                }
            };
            actions.push((Action::Cast, problem));
        }
        if land_face(s, t, slot).is_some() {
            let problem = no_priority.or_else(|| match playable_lands(s, t, player) {
                Ok(lands) if lands.contains(slot) => None,
                Ok(_) | Err(Refusal::LandPlayed)
                    if rule_change::prohibits_play_land_from_zone(
                        s,
                        t,
                        player,
                        rule_change::zone_for(s, player, slot),
                    ) || only_prohibited_names(s, t, player, slot) =>
                {
                    Some(Failure::RuleChange)
                }
                Ok(_) => Some(Failure::Zone),
                Err(reason) => Some(failed(reason)),
            });
            actions.push((Action::PlayLand, problem));
        }
    }

    let controls = s
        .controller_or_owner(slot)
        .map_or_else(|| s.holds(player, slot), |seat| seat == player);
    let borrows = mana::may_tap_for_mana(s, t, player, slot);
    let control = (!controls && !borrows).then_some(Failure::Controller);
    let mut printed_mana = 0;
    for (id, a) in s.abilities(t, slot) {
        if !matches!(a.kind(), AbilityKind::Activated | AbilityKind::Mana) {
            continue;
        }
        if a.kind() == AbilityKind::Mana {
            printed_mana |= a.produces().colors;
        }
        // A special action of a permanent is no activated ability, so nothing that stops those
        // stops it, and any player may take it.
        if a.is_special_action_of_a_permanent() {
            let problem = match no_priority {
                Some(reason) => Some(reason),
                None => crate::game::ignoring::failure(s, t, player, slot, id, a)?,
            };
            actions.push((Action::Activate(id), problem));
            continue;
        }
        // An ability for the controller's opponents asks for its player itself, and one for any
        // player asks nothing.
        let control = control.filter(|_| !a.is_for_others());
        let problem = if let Some(reason) = no_priority.or(control) {
            Some(reason)
        } else if a.kind() == AbilityKind::Mana {
            mana_failure(s, t, &now, slot, Some((id, a)))?
        } else if let Some(reason) = locked.filter(|_| !a.is_special_action()) {
            Some(reason)
        } else if !a.is_special_action() && activation::prohibited(s, t, player, slot) {
            Some(Failure::RuleChange)
        } else {
            activation::activation_failure::<L, true, true>(s, t, &now, slot, id, a)
        };
        actions.push((Action::Activate(id), problem));
    }
    if object.on_battlefield() && s.intrinsic_mana(t, slot) & !printed_mana != 0 {
        let reason = match no_priority.or(control) {
            Some(reason) => Some(reason),
            None => mana_failure(s, t, &now, slot, None)?,
        };
        actions.push((Action::IntrinsicMana, reason));
    }
    now.complete()?;
    Ok(actions)
}

/// Mana abilities have their own priority options (see [CR 605.3a]): "A player may
/// activate an activated mana ability whenever they have priority". A plain mana
/// option identifies a product instead of an ability and may represent several
/// interchangeable sources.
///
/// [CR 605.3a]: https://yawgatog.com/resources/magic-rules/#R6053a
fn mana_failure<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L>,
    slot: L::Slot,
    printed: Option<(ObjectAbility, &Ability)>,
) -> Result<Option<Failure>, Full> {
    let player = now.player;
    let locked = if s.object(slot).on_battlefield() {
        rule_change::mana_locked(s, t, player).stops(slot, s.derived(slot))
    } else {
        rule_change::card_mana_locked(s, t, player, slot)
    };
    if locked {
        return Ok(Some(Failure::RuleChange));
    }
    let mut options: L::Queue<Opt<L>, OPTIONS> = Default::default();
    mana::instant_options(s, t, player, &mut options)?;
    mana::standalone_options(s, t, player, &mut options);
    let represents = |other| other == slot || interchangeable(s, slot, other);
    for &opt in options.iter() {
        if let Opt::Activate {
            slot: other,
            ability,
        } = opt
            && represents(other)
            && printed.is_some_and(|(id, _)| id == ability)
        {
            return Ok(None);
        }
        if let Opt::Mana { slot: other, color } = opt
            && represents(other)
            && printed.map_or_else(|| s.intrinsic_mana(t, slot), |(_, a)| a.produces().colors)
                & (1 << color as u8)
                != 0
        {
            return Ok(None);
        }
    }
    if let Some((id, a)) = printed {
        Ok(
            activation::activation_failure::<L, true, true>(s, t, now, slot, id, a)
                .or(Some(Failure::Cost)),
        )
    } else {
        Ok(activation::tap_failure(s, t, slot).or(Some(Failure::Cost)))
    }
}

/// Why `player`, who has priority, can't pay for the special action `a` of the permanent in `slot`
/// now, if they can't: what [`crate::game::ignoring`] asks of it, which no ban on activating
/// abilities reaches.
#[cold]
#[inline(never)]
pub(crate) fn special_action_failure<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    ability: ObjectAbility,
    a: &Ability,
) -> Result<Option<Failure>, Full> {
    let now = Situation::<L>::of(player);
    let failure = activation::activation_failure::<L, true, true>(s, t, &now, slot, ability, a);
    now.complete()?;
    Ok(failure)
}
