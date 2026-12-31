//! The wordings of a replacement effect's condition that do not lead with "if".

use super::super::Ctx;
use super::super::conditions::adamant_color;
use crate::continuous::{Replaced, Rewrite};
use crate::cost::CastingKind;

impl Ctx {
    /// The wordings of a condition on how this permanent enters that do not lead with "if":
    /// "enters tapped unless a player has 13 or less life", "escapes with a +1/+1 counter
    /// on it", "enters with a +1/+1 counter on it if you attacked this turn", and "If this
    /// creature was kicked, it enters with ...". `None` for every other shape.
    pub(super) fn worded_after(
        &mut self,
        replaces: Replaced,
        rewrite: Rewrite,
        condition: crate::Condition,
        first: &str,
    ) -> Option<String> {
        // "If a source you control would deal noncombat damage to a permanent or player while
        // there are four or more card types among cards in your graveyard, it deals double
        // that damage instead."
        // A prevention says "it deals" nowhere, so it keeps the leading "if".
        if matches!(replaces, Replaced::Damage(_))
            && matches!(condition, crate::Condition::Compare(..))
            && first.contains(", it deals ")
        {
            let condition = self.condition(condition);
            return Some(first.replacen(
                ", it deals ",
                &format!(" while {condition}, it deals "),
                1,
            ));
        }
        // "If a creature you control would enter while you control an attacking creature, instead it
        // enters tapped and attacking."
        if rewrite == Rewrite::EntersTappedAndAttacking {
            let condition = self.condition(condition);
            return Some(first.replacen(
                " would enter, ",
                &format!(" would enter while {condition}, "),
                1,
            ));
        }
        // "If damage would be dealt to Jared Carthalion while you're the monarch, prevent that
        // damage".
        let dealt = format!(" be dealt to {}, ", self.this);
        if matches!(condition, crate::Condition::Holds(..)) && first.contains(&dealt) {
            let condition = self.condition(condition);
            let during = format!(" be dealt to {} while {condition}, ", self.this);
            return Some(first.replacen(&dealt, &during, 1));
        }
        if replaces != Replaced::ThisEnters {
            return None;
        }
        match (rewrite, condition) {
            (Rewrite::EntersTapped, crate::Condition::Not(&inner))
                if matches!(inner, crate::Condition::Compare(..)) =>
            {
                Some(format!("{first} unless {}", self.condition(inner)))
            }
            (
                Rewrite::EntersWithCounters(..)
                | Rewrite::EntersWithChoiceOfCounters(_)
                | Rewrite::EntersWithChosenCounters { .. }
                | Rewrite::EntersWithCounterChoice { .. },
                crate::Condition::Paid(CastingKind::Escape),
            ) => Some(first.replacen(" enters with ", " escapes with ", 1)),
            // "If X is 2 or less, it enters tapped", after the sentence that names the creature.
            (
                Rewrite::EntersWithCounters(..)
                | Rewrite::EntersWithCountersAnd(..)
                | Rewrite::EntersWithCountersAndAbility(..),
                crate::Condition::Paid(_),
            )
            | (Rewrite::EntersTapped, crate::Condition::Compare(crate::Amount::X, ..)) => {
                let test = self.condition(condition);
                let first = first.replacen(&self.this, "it", 1);
                Some(format!("if {test}, {first}"))
            }
            (Rewrite::EntersWithCounters(..), crate::Condition::SpentMana(cost))
                if adamant_color(cost).is_some() =>
            {
                Some(format!("if {}, {first}", self.condition(condition)))
            }
            (
                Rewrite::EntersWithCounters(kind, _),
                crate::Condition::Compare(crate::Amount::X, ..),
            ) => Some(self.counters_by_x(kind, condition, first)),
            (Rewrite::EntersWithCounters(..), _) => {
                Some(format!("{first} if {}", self.condition(condition)))
            }
            _ => None,
        }
    }
}
