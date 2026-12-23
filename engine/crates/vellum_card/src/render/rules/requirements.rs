//! Requirements to attack or block that a rule makes of creatures a filter accepts, as rules
//! text says them.

use super::super::Ctx;
use super::super::filters::Kind;
use crate::continuous::Governed;
use crate::effect::Objects;

impl Ctx {
    /// "This creature attacks each combat if able" or "Those tokens attack that player if able",
    /// where `what` is "each combat" or the player.
    pub(super) fn attacks_if_able(&mut self, objects: Objects, what: &str) -> String {
        let verb = if self.is_plural(objects) {
            "attack"
        } else {
            "attacks"
        };
        format!("{} {verb} {what} if able", self.objects(objects))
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
}
