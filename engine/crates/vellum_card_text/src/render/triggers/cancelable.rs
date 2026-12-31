//! A delayed triggered ability that a player may pay to stop before it triggers
//! ([`Trigger::cancelable_by`]), and an action that a player may pay for ([`Trigger::paid_action`]).

use super::super::Ctx;
use super::super::words::{mana_text, uncapitalized};
use crate::Behavior;
use crate::effect::Effect;
use crate::mana::ManaCost;
use crate::trigger::{DealtTo, Trigger, TriggerEvent};

impl Ctx {
    /// "It deals an additional 3 damage to that player or planeswalker at the beginning of your next
    /// upkeep step unless that player or that planeswalker's controller pays {U} before that step."
    pub(in crate::render) fn cancelable_delay(
        &mut self,
        ability: &'static crate::Ability,
        trigger: &'static Trigger,
        cost: ManaCost,
    ) -> Vec<String> {
        // The instruction before it dealt damage from the same source, so the source is "it" and
        // this damage is additional.
        let more = self.follows_damage();
        let was_it = self.this_is_it;
        self.this_is_it |= more;
        let mut clauses = self.body(ability.body());
        self.this_is_it = was_it;
        let mut lead = self.trigger_text(trigger);
        let mut payer = "that player or that planeswalker's controller pays";
        // Only a player can have been dealt the damage, never a planeswalker: "their next draw
        // step unless they pay {1}".
        if self.damages_players_alone() {
            lead = lead.replacen("that player's next", "their next", 1);
            payer = "they pay";
        }
        let step = if lead.ends_with(" step") { "" } else { " step" };
        if let Some(last) = clauses.last_mut() {
            if more {
                *last = last.replacen(" deals ", " deals an additional ", 1);
            }
            *last = format!(
                "{last} {}{step} unless {payer} {} before that step",
                uncapitalized(&lead),
                mana_text(cost)
            );
        }
        clauses
    }

    /// Whether the face is a spell whose delayed ability carries the spell itself, so that what
    /// the carried object dealt damage to was "dealt damage this way".
    pub(in crate::render) fn delays_over_this_spell(&self) -> bool {
        self.face.is_some_and(|face| {
            face.types
                .intersects(crate::Types::INSTANT.union(crate::Types::SORCERY))
                && face.abilities.iter().any(|ability| {
                    matches!(ability.body(), Behavior::Data(effect) if effect.any(&|e| {
                        matches!(
                            e,
                            Effect::Delay {
                                object: Some(crate::Objects::This),
                                ..
                            }
                        )
                    }))
                })
        })
    }

    /// Whether an ability of the face triggers on damage to a player.
    fn damages_players_alone(&self) -> bool {
        self.face.is_some_and(|face| {
            face.abilities.iter().any(|ability| {
                ability.trigger().is_some_and(|trigger| {
                    matches!(
                        trigger.event,
                        TriggerEvent::DealsDamage {
                            to: DealtTo::Player,
                            ..
                        }
                    )
                })
            })
        })
    }

    /// Whether the ability of the face that makes a delayed one deals damage itself.
    fn follows_damage(&self) -> bool {
        self.face.is_some_and(|face| {
            face.abilities.iter().any(|ability| {
                let Behavior::Data(effect) = ability.body() else {
                    return false;
                };
                effect.any(&|e| matches!(e, Effect::DealDamage { .. }))
                    && effect.any(&|e| matches!(e, Effect::Delay { .. }))
            })
        })
    }

    /// "Until end of turn, you may pay {1} any time you could cast an instant. If you do, prevent
    /// the next 1 damage that would be dealt to that permanent or player this turn."
    pub(in crate::render) fn paid_action(
        &mut self,
        ability: &'static crate::Ability,
        trigger: &'static Trigger,
    ) -> Vec<String> {
        let mut clauses = self.body(ability.body());
        if let Some(first) = clauses.first_mut() {
            *first = format!("if you do, {}", uncapitalized(first));
        }
        let cost = trigger.cancel_cost.map_or_else(String::new, mana_text);
        clauses.insert(
            0,
            format!("until end of turn, you may pay {cost} any time you could cast an instant"),
        );
        clauses
    }
}
