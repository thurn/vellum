//! Damage that is prevented or lowered by how much of it a source would deal, prevented by the colors
//! of its source, or dealt to the controller of its source instead.

use super::super::Ctx;
use super::super::filters::{Kind, zone_of};
use super::damage_kind;
use crate::continuous::DamageMatch;
use crate::effect::Recipients;
use crate::filter::Filter;
use crate::ids::Zone;

impl Ctx {
    /// "If a source would deal 3 or less damage to this creature, prevent that damage"
    /// ([`crate::Rewrite::PreventAllIfAtMost`]).
    pub(in crate::render) fn prevented_up_to(&mut self, matching: DamageMatch, n: u8) -> String {
        let (source, damage, to) = self.source_damage_recipient(matching);
        format!("if {source} would deal {n} or less {damage} to {to}, prevent that damage")
    }

    /// "If a source would deal 4 or more damage to a permanent or player, that source deals 3 damage
    /// to that permanent or player instead" ([`crate::Rewrite::AtMost`]).
    pub(in crate::render) fn limited_damage(&mut self, matching: DamageMatch, n: u8) -> String {
        let (source, damage, to) = self.source_damage_recipient(matching);
        let that = match matching.to {
            Some(Recipients::Players(_)) => "that player",
            Some(Recipients::Permanents(_)) => "that permanent",
            _ => "that permanent or player",
        };
        let more = u16::from(n) + 1;
        // "It deals 2 damage to you instead".
        if matching.to == Some(Recipients::Players(crate::Players::You)) {
            return format!(
                "if {source} would deal {more} or more {damage} to {to}, it deals {n} damage to \
                 {to} instead"
            );
        }
        format!(
            "if {source} would deal {more} or more {damage} to {to}, that source deals {n} damage to \
             {that} instead"
        )
    }

    /// "Prevent all damage that would be dealt to a creature by another creature if they share a
    /// color" ([`crate::Rewrite::PreventAllIfSharesColor`]).
    pub(in crate::render) fn prevented_sharing_color(&mut self, matching: DamageMatch) -> String {
        let (_, damage, to) = self.source_damage_recipient(matching);
        let source = (self.noun(matching.source, Kind::Permanent)).singular(Kind::Permanent);
        format!(
            "prevent all {damage} that would be dealt to {to} by another {source} if they share a color"
        )
    }

    /// "If an instant or sorcery spell of the chosen color would deal damage to you, it deals that
    /// damage to its controller instead" ([`crate::Rewrite::DealtToSourceController`]).
    pub(in crate::render) fn redirected_to_source_controller(
        &mut self,
        matching: DamageMatch,
    ) -> String {
        let (source, damage, to) = self.source_damage_recipient(matching);
        format!(
            "if {source} would deal {damage} to {to}, it deals that damage to its controller instead"
        )
    }

    /// "A source" or "an instant or sorcery spell", "damage" or "combat damage", and "you" or "a
    /// permanent or player".
    fn source_damage_recipient(&mut self, matching: DamageMatch) -> (String, &'static str, String) {
        let kind = if zone_of(matching.source) == Some(Zone::Stack) {
            Kind::Spell
        } else {
            Kind::Source
        };
        let source = if matching.source == Filter::Any {
            "a source".to_owned()
        } else {
            self.noun(matching.source, kind).indefinite(kind)
        };
        let to = matching.to.map_or_else(
            || "a permanent or player".to_owned(),
            |to| self.one_recipient(to),
        );
        (source, damage_kind(matching.combat), to)
    }
}
