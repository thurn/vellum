//! Prevention of part of the damage, and prevention after which something else happens.

use super::super::Ctx;
use super::super::filters::{Kind, zone_of};
use super::super::words::{number, with_article};
use super::damage_kind;
use crate::continuous::{DamageMatch, Rewrite};
use crate::counter::CounterKind;
use crate::definition::CardDef;
use crate::effect::{Amount, Objects, Players, Recipients};
use crate::filter::Filter;
use crate::ids::Zone;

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
    /// What a rewrite of the damage `matching` accepts says where it prevents all of it and then
    /// does something for each damage, one clause for each sentence, or halves it, or has its source
    /// put counters and the damaged player mill instead. None for any other rewrite.
    pub(in crate::render) fn prevented_and_then(
        &mut self,
        matching: DamageMatch,
        rewrite: Rewrite,
    ) -> Option<Vec<String>> {
        if rewrite == Rewrite::PreventAndExileTop {
            return Some(vec![self.prevented_to_exile(matching)]);
        }
        if rewrite == Rewrite::HalveRoundedDown {
            return Some(vec![self.replaced_damage(matching, super::Dealt::Half)]);
        }
        if let Rewrite::CountersOnThisAndDamagedPlayerMills(kind) = rewrite {
            return Some(vec![self.counters_and_damaged_player_mills(matching, kind)]);
        }
        if let Rewrite::PreventAndMill(players) = rewrite {
            return Some(vec![self.prevented_to_mill(matching, players, 1)]);
        }
        if let Rewrite::PreventAndMillTimes { players, times } = rewrite {
            return Some(vec![self.prevented_to_mill(matching, players, times)]);
        }
        if let Rewrite::PreventAndAddCountersToDamaged(kind) = rewrite
            && matching.to == Some(Recipients::Permanents(Objects::AttachedTo))
        {
            let counter = format!("{} counters", kind.name());
            return Some(vec![format!(
                "{} and put that many {counter} on it",
                self.all_prevented(matching)
            )]);
        }
        if rewrite == Rewrite::PreventAndShuffleIntoLibrary {
            return Some(vec![format!(
                "{} and that creature's owner shuffles it into their library",
                self.all_prevented(matching)
            )]);
        }
        let then = if rewrite == Rewrite::PreventAndGainLife {
            "you gain life equal to the damage prevented this way".to_owned()
        } else if let Rewrite::PreventAndAddCountersToDamaged(kind) = rewrite {
            let counter = with_article(&format!("{} counter", kind.name()));
            format!("put {counter} on that creature for each 1 damage prevented this way")
        } else if let Rewrite::PreventAndCreateTokens(token) = rewrite {
            let token = self.tokens(token.0, Amount::Fixed(1));
            format!("create {token} for each 1 damage prevented this way")
        } else {
            return None;
        };
        Some(vec![self.all_prevented(matching), then])
    }

    /// "If noncombat damage would be dealt to you, prevent that damage", "if a spell you control
    /// would deal damage to an opponent, prevent that damage".
    fn all_prevented(&mut self, matching: DamageMatch) -> String {
        let damage = damage_kind(matching.combat);
        let to = match matching.to {
            None => "a permanent or player".to_owned(),
            // One of them is dealt it: "another creature you control".
            Some(Recipients::Permanents(Objects::Other(&Objects::All { filter, .. }))) => {
                let one = self.noun(filter, Kind::Permanent);
                format!("another {}", one.singular(Kind::Permanent))
            }
            Some(to) => self.one_recipient(to),
        };
        if matching.source == Filter::Any {
            return format!("if {damage} would be dealt to {to}, prevent that damage");
        }
        // "If this creature would deal combat damage to a creature".
        if let Filter::OneOf(Objects::This) = matching.source {
            let this = self.this.clone();
            return format!("if {this} would deal {damage} to {to}, prevent that damage");
        }
        // "A spell you control", and "a source you control" of anything else.
        let kind = if zone_of(matching.source) == Some(Zone::Stack) {
            Kind::Spell
        } else {
            Kind::Source
        };
        let source = self.noun(matching.source, kind).indefinite(kind);
        format!("if {source} would deal {damage} to {to}, prevent that damage")
    }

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

    /// "If damage would be dealt to this creature, prevent that damage and remove that many +1/+1
    /// counters from it" ([`crate::Rewrite::PreventAndRemoveUpTo`]), or with a token "prevent that
    /// damage, remove that many +1/+1 counters from this creature, and create that many [tokens]"
    /// ([`crate::Rewrite::PreventRemoveAndCreateTokens`]).
    pub(in crate::render) fn prevented_to_remove(
        &mut self,
        kind: CounterKind,
        token: Option<&'static CardDef>,
    ) -> String {
        let (this, name) = (self.this.clone(), kind.name());
        let Some(token) = token else {
            return format!(
                "if damage would be dealt to {this}, prevent that damage and remove that many \
                 {name} counters from it"
            );
        };
        let tokens = self.tokens(token, Amount::ThatMany);
        format!(
            "if damage would be dealt to {this}, prevent that damage, remove that many {name} \
             counters from {this}, and create {tokens}"
        )
    }

    /// "If damage would be dealt to this creature while it has a +1/+1 counter on it, prevent that
    /// damage and remove that many +1/+1 counters from it"
    /// ([`crate::Rewrite::PreventAndRemoveCounters`]), and the clause of the ability `then` that
    /// triggers "when one or more counters are removed from this creature this way".
    pub(in crate::render) fn prevented_to_remove_counted(
        &mut self,
        kind: CounterKind,
        then: Option<crate::AbilityIx>,
    ) -> Vec<String> {
        let (this, name) = (self.this.clone(), kind.name());
        let mut clauses = vec![format!(
            "if damage would be dealt to {this} while it has a {name} counter on it, prevent that \
             damage and remove that many {name} counters from it"
        )];
        if let Some(then) = then {
            clauses.extend(self.reflexive_led(
                &format!("one or more counters are removed from {this} this way"),
                then,
                false,
            ));
        }
        clauses
    }

    /// "If damage would be dealt to this creature while it has a +1/+1 counter on it, prevent that
    /// damage, remove that many +1/+1 counters from it, then give each player a rad counter for
    /// each +1/+1 counter removed this way" ([`crate::Rewrite::PreventRemoveAndDistribute`]).
    pub(in crate::render) fn prevented_to_distribute(
        &self,
        remove: CounterKind,
        give: CounterKind,
    ) -> String {
        let (this, name) = (&self.this, remove.name());
        let given = with_article(&format!("{} counter", give.name()));
        format!(
            "if damage would be dealt to {this} while it has a {name} counter on it, prevent that \
             damage, remove that many {name} counters from it, then give each player {given} for \
             each {name} counter removed this way"
        )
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

    /// "If damage would be dealt to you, exile that many cards from your graveyard instead. If you
    /// can't, you lose the game" ([`crate::Rewrite::ExileGraveyardOrLose`]).
    pub(in crate::render) fn exiled_from_graveyard_or_lost(
        &mut self,
        matching: DamageMatch,
    ) -> Vec<String> {
        let damage = damage_kind(matching.combat);
        let to = matching.to.map_or_else(
            || "a permanent or player".to_owned(),
            |to| self.one_recipient(to),
        );
        vec![
            format!(
                "if {damage} would be dealt to {to}, exile that many cards from your graveyard \
                 instead"
            ),
            "if you can't, you lose the game".to_owned(),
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
