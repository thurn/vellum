//! Prevention of part of the damage, and prevention after which something else happens.

use super::super::Ctx;
use super::super::filters::Kind;
use super::super::words::number;
use super::damage_kind;
use crate::continuous::DamageMatch;
use crate::effect::Players;
use crate::filter::Filter;

/// "If a source would deal damage to this creature, prevent that damage. The source's controller
/// draws cards equal to the damage prevented this way"
/// ([`crate::Rewrite::PreventAndSourceControllerDraws`]).
pub(in crate::render) fn source_controller_draws(this: &str) -> Vec<String> {
    vec![format!(
        "if a source would deal damage to {this}, prevent that damage. The source's controller \
         draws cards equal to the damage prevented this way"
    )]
}

impl Ctx {
    /// "If a source would deal damage to you or a permanent you control, prevent half that damage,
    /// rounded up" ([`crate::Rewrite::PreventHalfRoundedUp`]).
    pub(in crate::render) fn half_prevented(&mut self, matching: DamageMatch) -> String {
        let source = self.noun(matching.source, Kind::Source);
        let source = source.indefinite(Kind::Source);
        let damage = damage_kind(matching.combat);
        let to = matching.to.map_or_else(
            || "a permanent or player".to_owned(),
            |to| self.one_recipient(to),
        );
        format!("if {source} would deal {damage} to {to}, prevent half that damage, rounded up")
    }

    /// "If combat damage would be dealt to this creature, prevent that damage and exile that many
    /// cards from the top of your library" ([`crate::Rewrite::PreventAndExileTop`]).
    pub(in crate::render) fn prevented_to_exile(&mut self, matching: DamageMatch) -> String {
        let damage = damage_kind(matching.combat);
        let to = matching.to.map_or_else(
            || "a permanent or player".to_owned(),
            |to| self.one_recipient(to),
        );
        format!(
            "if {damage} would be dealt to {to}, prevent that damage and exile that many cards \
             from the top of your library"
        )
    }

    /// "If damage would be dealt to you, prevent that damage. Exile a card from your graveyard for
    /// each 1 damage prevented this way" ([`crate::Rewrite::PreventAndExileFromGraveyard`]).
    pub(in crate::render) fn prevented_to_exile_from_graveyard(
        &mut self,
        matching: DamageMatch,
    ) -> Vec<String> {
        let damage = damage_kind(matching.combat);
        let to = matching.to.map_or_else(
            || "a permanent or player".to_owned(),
            |to| self.one_recipient(to),
        );
        vec![
            format!("if {damage} would be dealt to {to}, prevent that damage"),
            "exile a card from your graveyard for each 1 damage prevented this way".to_owned(),
        ]
    }

    /// "If a source you control would deal damage to an opponent, prevent that damage and each
    /// opponent mills that many cards" ([`crate::Rewrite::PreventAndMill`]), or "if damage would
    /// be dealt to you, prevent that damage and mill twice that many cards"
    /// ([`crate::Rewrite::PreventAndMillTimes`]).
    pub(in crate::render) fn prevented_to_mill(
        &mut self,
        matching: DamageMatch,
        players: Players,
        times: u8,
    ) -> String {
        let many = match times {
            1 => "that many cards".to_owned(),
            2 => "twice that many cards".to_owned(),
            n => format!("{} times that many cards", number(n)),
        };
        let source = self.noun(matching.source, Kind::Source);
        let source = source.indefinite(Kind::Source);
        let damage = damage_kind(matching.combat);
        let to = matching.to.map_or_else(
            || "a permanent or player".to_owned(),
            |to| self.one_recipient(to),
        );
        let mills = self.clause(players, ("mill", "mills"), |_| many.clone());
        if matching.source == Filter::Any {
            return format!("if {damage} would be dealt to {to}, prevent that damage and {mills}");
        }
        format!("if {source} would deal {damage} to {to}, prevent that damage and {mills}")
    }

    /// "If this creature would deal combat damage to a player, prevent that damage. This creature's
    /// controller and that player each draw half that many cards, rounded down"
    /// ([`crate::Rewrite::PreventAndBothDrawHalf`]).
    pub(in crate::render) fn prevented_and_both_draw(&mut self, matching: DamageMatch) -> String {
        let this = self.this_word();
        let damage = damage_kind(matching.combat);
        let to = matching
            .to
            .map_or_else(|| "a player".to_owned(), |to| self.one_recipient(to));
        let owner = super::super::words::capitalized(&this);
        format!(
            "if {this} would deal {damage} to {to}, prevent that damage. {owner}'s controller and \
             that player each draw half that many cards, rounded down"
        )
    }
}
