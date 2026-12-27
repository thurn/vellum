//! Damage to a player that has that player mill cards instead.

use super::super::Ctx;
use super::super::filters::Kind;
use super::damage_kind;
use crate::continuous::DamageMatch;

impl Ctx {
    /// "If a Zombie you control would deal combat damage to a player, instead that player mills that
    /// many cards" ([`crate::Rewrite::InsteadDamagedPlayerMills`]).
    pub(in crate::render) fn damaged_player_mills(&mut self, matching: DamageMatch) -> String {
        let source = self.noun(matching.source, Kind::Source);
        // Only a creature deals combat damage: "a Zombie you control", not "a Zombie source".
        let mut source = source.indefinite(Kind::Source);
        if matching.combat == Some(true) {
            source = source.replacen(" source", "", 1);
        }
        let damage = damage_kind(matching.combat);
        let to = matching
            .to
            .map_or_else(|| "a player".to_owned(), |to| self.one_recipient(to));
        format!(
            "if {source} would deal {damage} to {to}, instead that player mills that many cards"
        )
    }
}
