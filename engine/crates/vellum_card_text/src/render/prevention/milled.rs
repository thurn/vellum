//! Damage to a player that has that player mill cards instead.

use super::super::Ctx;
use super::super::filters::Kind;
use super::damage_kind;
use crate::continuous::DamageMatch;
use crate::counter::CounterKind;
use crate::effect::Objects;
use crate::filter::Filter;

impl Ctx {
    /// "If a Zombie you control would deal combat damage to a player, instead that player mills that
    /// many cards" ([`crate::Rewrite::InsteadDamagedPlayerMills`]).
    pub(in crate::render) fn damaged_player_mills(&mut self, matching: DamageMatch) -> String {
        let event = self.would_deal_to_player(matching);
        format!("{event}, instead that player mills that many cards")
    }

    /// "If damage would be dealt to a player, that player exiles that many cards from the top of
    /// their library instead" ([`crate::Rewrite::InsteadDamagedPlayerExiles`]).
    pub(in crate::render) fn damaged_player_exiles(&mut self, matching: DamageMatch) -> String {
        let event = if matching.source == Filter::Any {
            let damage = damage_kind(matching.combat);
            let to = matching
                .to
                .map_or_else(|| "a player".to_owned(), |to| self.one_recipient(to));
            format!("if {damage} would be dealt to {to}")
        } else {
            self.would_deal_to_player(matching)
        };
        format!("{event}, that player exiles that many cards from the top of their library instead")
    }

    /// "If Szadek would deal combat damage to a player, instead put that many +1/+1 counters on
    /// Szadek and that player mills that many cards"
    /// ([`crate::Rewrite::CountersOnThisAndDamagedPlayerMills`]).
    pub(in crate::render) fn counters_and_damaged_player_mills(
        &mut self,
        matching: DamageMatch,
        kind: CounterKind,
    ) -> String {
        let event = self.would_deal_to_player(matching);
        format!(
            "{event}, instead put that many {} counters on {} and that player mills that many cards",
            kind.name(),
            self.this_word()
        )
    }

    /// "If a Zombie you control would deal combat damage to a player".
    fn would_deal_to_player(&mut self, matching: DamageMatch) -> String {
        if matching.source == Filter::OneOf(&Objects::This) {
            let damage = damage_kind(matching.combat);
            let to = matching
                .to
                .map_or_else(|| "a player".to_owned(), |to| self.one_recipient(to));
            return format!("if {} would deal {damage} to {to}", self.this_word());
        }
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
        format!("if {source} would deal {damage} to {to}")
    }
}
