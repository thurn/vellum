//! What an [`Effect::Delay`] may schedule and carry.

use super::super::trigger::{self as trigger_checks, counts_damage};
use super::{Checked, Malformed, Scope};
use crate::ability::AbilityKind;
use crate::effect::{Amount, Effect, Objects, Players};
use crate::ids::Zone;

impl Scope<'_> {
    /// Whether `effect`, an [`Effect::Delay`], names one of the face's own delayed abilities, and
    /// carries only what such an ability can ([`Malformed::Delayed`]).
    pub(super) const fn delay(self, effect: &Effect) -> Checked {
        let Effect::Delay {
            ability,
            carrying,
            object,
            player,
        } = effect
        else {
            return Ok(());
        };
        let abilities = self.face.abilities;
        // "At the beginning of that turn's end step", of the turn of the player it carries beside
        // what the instruction before acted on.
        if let (Some(Objects::Those), Some(_), None) = (object, player, carrying) {
            return if ability.index() < abilities.len()
                && matches!(abilities[ability.index()].trigger(), Some(t) if t.waits_for_their_turn() && matches!(t.event, crate::TriggerEvent::Step(_)))
            {
                Ok(())
            } else {
                Err(Malformed::Delayed)
            };
        }
        // "At the beginning of each of that player's upkeeps, if that card is exiled", of the spell the
        // instruction before exiled and the player who controlled it.
        if let (Some(Objects::ExiledThisWay), Some(_), None) = (object, player, carrying) {
            return if ability.index() < abilities.len()
                && matches!(abilities[ability.index()].trigger(), Some(t) if t.delayed
                    && matches!(t.whose, Players::ThatPlayer)
                    && trigger_checks::while_exiled(t))
            {
                Ok(())
            } else {
                Err(Malformed::Delayed)
            };
        }
        let delayed = beside_player(*player, *object, *carrying)
            && ability.index() < abilities.len()
            && match abilities[ability.index()].trigger() {
                Some(trigger) => {
                    trigger.delayed
                        && !trigger.exact_turn
                        && (!trigger.that_phase || carrying.is_none())
                        && (carrying.is_none() || !counts_damage(trigger))
                        // "That player's" step waits for the player it carries, so it needs one.
                        && (player.is_some() || !matches!(trigger.whose, Players::ThatPlayer))
                        && lasts_with(
                            trigger,
                            (*player, *object, *carrying),
                            matches!(self.ability.kind(), AbilityKind::Activated | AbilityKind::Triggered),
                        )
                        && !matches!(trigger.event, crate::TriggerEvent::Reflexive)
                }
                None => false,
            }
            && !matches!(
                object,
                Some(
                    Objects::All {
                        zone: Zone::Library
                            | Zone::Hand
                            | Zone::Graveyard
                            | Zone::Exile
                            | Zone::Stack
                            | Zone::Command,
                        ..
                    } | Objects::InZoneOf { .. }
                        | Objects::CardsIn { .. }
                        | Objects::ExiledWithThis
                        | Objects::LastExiledCreatureWithThis
                        | Objects::ChosenPermanent
                        | Objects::Pair
                        | Objects::LibraryTop { .. }
                        | Objects::LibraryBottom { .. }
                        | Objects::AllButLibraryBottom { .. }
                        | Objects::TopOfYourGraveyard(_)
                        | Objects::GraveyardTop { .. }
                        | Objects::GraveyardBottom(_)
                        | Objects::Matching(..)
                )
            )
            // "That token" and "the exiled card", "that card and the sacrificed card", or what this
            // was attached to, or its target, and all that was exiled with it, or the creature that "blocks or
            // becomes blocked" is about and the one on the other side of the block.
            && !matches!(
                object,
                Some(Objects::And(first, second))
                    if !matches!(
                        (first, second),
                        (&Objects::Those, &Objects::ExiledThisWay)
                            | (
                                &Objects::AttachedTo | &Objects::Target(_),
                                &Objects::Those
                            )
                            | (&Objects::Target(_), &Objects::Paid(crate::CostAction::Sacrifice))
                            | (&Objects::Carried, &Objects::TriggeredOn)
                    )
            );
        if delayed {
            Ok(())
        } else {
            Err(Malformed::Delayed)
        }
    }
}

/// Whether a delayed ability can carry `player` ([`crate::effect::build::delay_with_player`] or
/// [`crate::effect::build::delay_for_player`]). The card and the player take the two places of the
/// ability's information, so at most one card of a graveyard is carried beside a player: the one a trigger
/// is about, or the ability's source that its cost sacrificed.
const fn beside_player(
    player: Option<Players>,
    object: Option<Objects>,
    carrying: Option<Amount>,
) -> bool {
    player.is_none()
        || matches!(
            (object, carrying),
            (
                None | Some(
                    Objects::TriggeredOnIn(Zone::Graveyard) | Objects::ThisIn(Zone::Graveyard)
                ),
                None
            )
        )
}

/// Whether a delayed ability that carries `player`, `object` and `carrying` may last as long as
/// `trigger` says. `of_an_ability` says an activated or triggered ability makes it.
const fn lasts_with(
    trigger: &crate::Trigger,
    (player, object, carrying): (Option<Players>, Option<Objects>, Option<Amount>),
    of_an_ability: bool,
) -> bool {
    trigger.until.is_none()
        || (trigger.is_paid_action() && object.is_some())
        || ((trigger_checks::watches_carried(trigger)
            // About the attack: what is carried is for the effect.
            || matches!(
                trigger.event,
                crate::TriggerEvent::PlayerAttacks(_)
            ))
            && object.is_some()
            && trigger_checks::carries_until(trigger))
        || (matches!(object, Some(Objects::Those))
            && trigger_checks::while_exiled(trigger))
        // It carries the permanent it is about apart from what its effect finds.
        || (matches!(object, Some(Objects::And(Objects::Those, Objects::ExiledThisWay)))
            && trigger_checks::while_first_carried_remains(trigger))
        // A number alone, of an ability about whatever does the event.
        || (object.is_none()
            && player.is_none()
            && carrying.is_some()
            && matches!(trigger.event, crate::TriggerEvent::Attacks)
            && !trigger_checks::watches_carried(trigger)
            && trigger_checks::carries_until(trigger))
        || (object.is_some()
            && of_an_ability
            && trigger_checks::while_source(trigger))
        // "When this creature leaves the battlefield this turn, sacrifice that creature": it
        // watches its own source, and what it carries is for the effect.
        || (object.is_some() && trigger_checks::leaves_this_turn(trigger))
}
