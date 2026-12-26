//! Two changes to a rule that Oracle text says in one sentence.

use super::super::Ctx;
use super::super::abilities::sentences;
use super::super::filters::Kind;
use crate::ability::Ability;
use crate::continuous::{Governed, RuleChange};
use crate::effect::{Effect, Objects};
use crate::{Duration, When};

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

    /// "During your turn, your opponents can't cast spells or activate abilities of artifacts,
    /// creatures, or enchantments." Both abilities are bans on the same players during your
    /// turn ([CR 101.2](https://yawgatog.com/resources/magic-rules/#R1012): "the "can't"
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
        let who = if who == "each opponent" {
            "your opponents"
        } else {
            who
        };
        Some(sentences(&[format!(
            "during your turn, {who} can't {first} or {second}"
        )]))
    }
}
