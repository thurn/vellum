//! Requirements to attack or block that a rule makes of creatures a filter accepts, as rules
//! text says them.

use super::super::Ctx;
use super::super::filters::Kind;
use crate::continuous::{Duration, Governed, RuleChange};
use crate::effect::{Effect, Objects};

impl Ctx {
    /// "This creature attacks each combat if able" or "Those tokens attack that player if able",
    /// where `what` is "each combat" or the player.
    pub(in crate::render) fn attacks_if_able(&mut self, objects: Objects, what: &str) -> String {
        let verb = if self.is_plural(objects) {
            "attack"
        } else {
            "attacks"
        };
        format!("{} {verb} {what} if able", self.objects(objects))
    }

    /// "This creature blocks each combat if able" or "Target creature blocks this turn if able",
    /// where `when` is "each combat" or "this turn".
    pub(in super::super) fn blocks_any_if_able(&mut self, objects: Objects, when: &str) -> String {
        let verb = if self.is_plural(objects) {
            "block"
        } else {
            "blocks"
        };
        format!("{} {verb} {when} if able", self.objects(objects))
    }

    /// "Target creature attacks or blocks this turn if able": the two requirements, each of which
    /// applies on the turns when the creature could obey it.
    pub(in super::super) fn attacks_or_blocks(&mut self, effects: &[Effect]) -> Option<String> {
        let [
            Effect::ChangeRule {
                rule:
                    RuleChange {
                        what: Governed::MustAttack(attacker),
                        ..
                    },
                duration: Duration::EndOfTurn,
            },
            Effect::ChangeRule {
                rule:
                    RuleChange {
                        what: Governed::BlocksAnyIfAble(blocker),
                        ..
                    },
                duration: Duration::EndOfTurn,
            },
        ] = effects
        else {
            return None;
        };
        if attacker != blocker {
            return None;
        }
        let verbs = if self.is_plural(*attacker) {
            "attack or block"
        } else {
            "attacks or blocks"
        };
        Some(format!(
            "{} {verbs} this turn if able",
            self.objects(*attacker)
        ))
    }

    /// "Each creature attacks each combat if able and attacks a player other than you if able",
    /// where `who` is "you".
    pub(super) fn attacks_others(&mut self, objects: Objects, who: &str) -> String {
        let creatures = if let Objects::All { zone, filter } = objects {
            let kind = Kind::of_zone(zone);
            format!("each {}", self.noun(filter, kind).singular(kind))
        } else {
            self.objects(objects)
        };
        format!(
            "{creatures} attacks each combat if able and attacks a player other than {who} if able"
        )
    }

    /// "Target creature blocks it if able", said with its duration where an effect starts it
    /// (`change_rule`).
    pub(super) fn blocks_if_able(&mut self, what: Governed) -> String {
        let Governed::BlocksIfAble {
            blockers,
            attackers,
        } = what
        else {
            return String::new();
        };
        let verb = if self.is_plural(blockers) {
            "block"
        } else {
            "blocks"
        };
        let blockers = self.objects(blockers);
        format!("{blockers} {verb} {} if able", self.objects(attackers))
    }

    /// "Target creature defending player controls blocks it this combat if able." of a trigger in
    /// combat, and "Target creature blocks target creature this turn if able." of a spell or
    /// activated ability.
    pub(in super::super) fn blocks_one_this_turn(&mut self, what: Governed) -> String {
        let Governed::BlocksIfAble {
            blockers,
            attackers,
        } = what
        else {
            return String::new();
        };
        let verb = if self.is_plural(blockers) {
            "block"
        } else {
            "blocks"
        };
        let blockers = self.objects(blockers);
        let (attackers, when) = if self.trigger.is_none() {
            (self.objects(attackers), "this turn")
        } else if attackers == Objects::This {
            ("it".to_owned(), "this combat")
        } else {
            (self.objects(attackers), "this combat")
        };
        format!("{blockers} {verb} {attackers} {when} if able")
    }
}
