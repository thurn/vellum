//! Two changes to a rule that Oracle text says in one sentence.

use super::super::Ctx;
use super::super::abilities::sentences;
use super::super::filters::Kind;
use crate::ability::Ability;
use crate::continuous::{Governed, Named, RuleChange};
use crate::effect::{Effect, Objects};
use crate::{Condition, Duration, When};

impl Ctx {
    /// Whose loyalty abilities a rule change is of: "planeswalkers'", of all of them.
    pub(in crate::render) fn whose_loyalty(&mut self, objects: Objects) -> String {
        if let Objects::All { filter, .. } = objects {
            let kind = Kind::Permanent;
            format!("{}'", self.noun(filter, kind).plural(kind))
        } else {
            self.objects_possessive(objects)
        }
    }

    /// "Your opponents can't cast spells or activate planeswalkers' loyalty abilities this turn.":
    /// two bans that a resolving effect puts on the same players for the turn, and what follows
    /// them.
    pub(in crate::render) fn joined_player_bans(
        &mut self,
        effects: &[Effect],
    ) -> Option<Vec<String>> {
        let [
            Effect::ChangeRule {
                rule:
                    first @ RuleChange {
                        what: Governed::CastSpells(_),
                        when: When::Never,
                        ..
                    },
                duration: Duration::EndOfTurn,
            },
            Effect::ChangeRule {
                rule:
                    second @ RuleChange {
                        what: Governed::ActivateLoyaltyAbilities(_),
                        when: When::Never,
                        ..
                    },
                duration: Duration::EndOfTurn,
            },
            rest @ ..,
        ] = effects
        else {
            return None;
        };
        if first.players != second.players {
            return None;
        }
        let first = self.rule_change(first);
        let second = self.rule_change(second);
        let (who, first) = first.split_once(" can't ")?;
        let (_, second) = second.split_once(" can't ")?;
        let who = if who == "each opponent" {
            "your opponents"
        } else {
            who
        };
        let mut clauses = vec![format!("{who} can't {first} or {second} this turn")];
        clauses.extend(self.sequence(rest));
        Some(clauses)
    }

    /// "[Before]. Until your next turn, spells with the chosen name can't be cast and lands with the
    /// chosen name can't be played.": two bans on one name chosen as the effect resolves, for as
    /// long, and what comes before and after them.
    pub(in crate::render) fn joined_name_bans(
        &mut self,
        effects: &[Effect],
    ) -> Option<Vec<String>> {
        let at = effects.windows(2).position(|pair| {
            matches!(
                pair,
                [
                    Effect::ChangeRule {
                        rule: RuleChange {
                            what: Governed::CastNamed(Named::SpellChosen),
                            players: first,
                            ..
                        },
                        duration: spells,
                    },
                    Effect::ChangeRule {
                        rule: RuleChange {
                            what: Governed::PlayLandsNamed(Named::SpellChosen),
                            players: second,
                            ..
                        },
                        duration: lands,
                    },
                ] if first == second && spells == lands
            )
        })?;
        let (before, bans) = effects.split_at(at);
        let (spells, rest) = bans.split_first()?;
        let (
            Effect::ChangeRule {
                rule: played,
                duration: _,
            },
            after,
        ) = rest.split_first()?
        else {
            return None;
        };
        let mut clauses = self.sequence(before);
        let spells = self.effect(spells).join(" ");
        clauses.push(format!("{spells} and {}", self.rule_change(played)));
        clauses.extend(self.sequence(after));
        Some(clauses)
    }

    /// "This turn and next turn, creatures can't attack, and players and permanents can't be the
    /// targets of spells or activated abilities.": two rule changes that both last so.
    pub(in crate::render) fn joined_bans_of_two_turns(
        &mut self,
        effects: &[Effect],
    ) -> Option<Vec<String>> {
        let [
            Effect::ChangeRule {
                rule: first,
                duration: Duration::EndOfNextTurn,
            },
            Effect::ChangeRule {
                rule: second,
                duration: Duration::EndOfNextTurn,
            },
        ] = effects
        else {
            return None;
        };
        let (first, second) = (self.rule_change(first), self.rule_change(second));
        Some(vec![format!(
            "this turn and next turn, {first}, and {second}"
        )])
    }

    /// "You may spend mana as though it were mana of any color to cast spells you don't own or to
    /// activate abilities of permanents you control but don't own."
    pub(in crate::render) fn joined_any_color(
        &mut self,
        before: &Ability,
        ability: &Ability,
    ) -> Option<String> {
        let first = self.rule_change(before.rule()?);
        let second = self.rule_change(ability.rule()?);
        let (said, _) = first.split_once(" to cast ")?;
        let second = second.strip_prefix(said)?;
        Some(sentences(&[format!("{first} or{second}")]))
    }

    /// "During your turn, your opponents can't cast spells or activate abilities of artifacts,
    /// creatures, or enchantments." Both abilities are bans on the same players during your
    /// turn, or during combat ([CR 101.2](https://yawgatog.com/resources/magic-rules/#R1012): "the "can't"
    /// effect takes precedence").
    pub(in crate::render) fn joined_prohibitions(
        &mut self,
        before: &Ability,
        ability: &Ability,
    ) -> Option<String> {
        let first = self.rule_change(before.rule()?);
        let second = self.rule_change(ability.rule()?);
        let (who, first) = first.split_once(" can't ")?;
        let (_, second) = second.split_once(" can't ")?;
        let who = match who {
            "each opponent" => "your opponents",
            "each player" => "players",
            other => other,
        };
        let when = match before.condition() {
            Some(Condition::During { .. }) => "during combat",
            _ => "during your turn",
        };
        Some(sentences(&[format!(
            "{when}, {who} can't {first} or {second}"
        )]))
    }
}
