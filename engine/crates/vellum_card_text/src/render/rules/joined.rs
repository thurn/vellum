//! Two changes to a rule that Oracle text says in one sentence.

use super::super::Ctx;
use super::super::abilities::sentences;
use crate::ability::Ability;

impl Ctx {
    /// "During your turn, your opponents can't cast spells or activate abilities of artifacts,
    /// creatures, or enchantments." Both abilities are bans on the same players during your
    /// turn ([CR 101.2](https://yawgatog.com/resources/magic-rules/#R1012): "the \"can't\"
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
