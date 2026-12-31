//! Where a replacement effect's clauses say its condition.

use super::super::Ctx;
use crate::ability::Ability;
use crate::continuous::{Replaced, Replacement, Rewrite};
use crate::effect::{Amount, Condition, Objects};
use crate::filter::Filter;

impl Ctx {
    /// Adds the condition of `ability`, a replacement effect, to its `clauses`, where it has one: "if
    /// you control a creature, ...", or "... unless it's your turn".
    pub(super) fn conditioned(&mut self, ability: &Ability, clauses: &mut [String]) {
        let &Replacement { replaces, rewrite } =
            ability.replacement().unwrap_or(&Replacement::NONE);
        if let Some(&condition) = ability.condition() {
            // "As long as you control a permanent of each color, prevent all damage that would
            // be dealt to you": five colors among them is each of the five (CR 105.1).
            if matches!(replaces, Replaced::DamageTo(_))
                && rewrite == Rewrite::PreventAll
                && is_each_color_you_control(condition)
            {
                if let Some(first) = clauses.first_mut() {
                    *first = format!("as long as you control a permanent of each color, {first}");
                }
                return;
            }
            // "This land enters tapped unless it's your first, second, or third turn of the
            // game."
            if rewrite == Rewrite::EntersTapped
                && condition == crate::Condition::NOT_IN_YOUR_FIRST_THREE_TURNS
            {
                if let Some(first) = clauses.first_mut() {
                    first.push_str(" unless it's your first, second, or third turn of the game");
                }
                return;
            }
            // "This creature enters tapped unless it's your turn."
            if rewrite == Rewrite::EntersTapped
                && condition
                    == crate::Condition::Not(&crate::Condition::TurnOf(crate::Players::You))
            {
                if let Some(first) = clauses.first_mut() {
                    first.push_str(" unless it's your turn");
                }
                return;
            }
            // "As long as a permanent left the battlefield under your control this turn, if a source
            // you control would deal noncombat damage": revolt's condition stands before the "if".
            // "As long as you control a creature, if damage dealt to a planeswalker" does too.
            // "As long as this Equipment is attached to a creature, the first time you would create
            // one or more tokens each turn" does too, and "as long as this creature is attacking,
            // prevent all damage".
            // "As long as this creature is untapped, all damage that would be dealt to you".
            let while_untapped =
                condition == Condition::Is(Objects::This, Filter::Not(&Filter::Tapped));
            // "All damage that would be dealt to you by artifacts is dealt to this creature
            // instead as long as it's untapped": a redirection from a kind of source says its
            // condition last.
            if condition == Condition::Not(&Condition::Is(Objects::This, Filter::Tapped))
                && matches!(
                    (replaces, rewrite),
                    (Replaced::Damage(_), Rewrite::DealtTo(_))
                )
            {
                if let Some(first) = clauses.first_mut() {
                    first.push_str(" as long as it's untapped");
                }
                return;
            }
            if matches!(replaces, Replaced::AllLoyaltyFromDamage(_))
                || matches!(
                    (replaces, rewrite),
                    (Replaced::Damage(_), Rewrite::DealtTo(_))
                ) && while_untapped
                || matches!(rewrite, Rewrite::MayCreateCopiesOf(_))
                || matches!(
                    (replaces, rewrite),
                    (Replaced::Damage(_), Rewrite::PreventAll)
                ) && matches!(condition, Condition::Is(Objects::This, Filter::Attacking))
                // "As long as you control another creature, prevent all damage".
                || matches!(
                    (replaces, rewrite),
                    (Replaced::Damage(_), Rewrite::PreventAll)
                ) && matches!(
                    condition,
                    Condition::Compare(Amount::Count(&Objects::Other(_)), ..)
                )
                || matches!(replaces, Replaced::Damage(_))
                    && ability.designation() == crate::ability::Designation::Revolt
                // "As long as you control another creature, prevent all damage that would be
                // dealt to this creature by spells that target it."
                || matches!(replaces, Replaced::Damage(matching)
                    if matching.source.reads_spell_targets())
            {
                let condition = self.condition(condition);
                if let Some(first) = clauses.first_mut() {
                    *first = format!("as long as {condition}, {first}");
                }
                return;
            }
            // "As long as Archelos is tapped, other permanents enter tapped": the permanents are
            // told apart from the one whose status is read.
            if matches!(replaces, Replaced::Enters { .. })
                && matches!(rewrite, Rewrite::EntersTapped | Rewrite::EntersUntapped)
                && matches!(condition, Condition::Is(Objects::This, _))
            {
                let condition = self.condition(condition);
                if let Some(first) = clauses.first_mut() {
                    let other = if first.starts_with("permanents ") {
                        "other "
                    } else {
                        ""
                    };
                    *first = format!("as long as {condition}, {other}{first}");
                }
                return;
            }
            if let Some(first) = clauses.first_mut()
                && let Some(clause) = self.worded_after(replaces, rewrite, condition, first)
            {
                *first = clause;
                return;
            }
            let condition = self.condition(condition);
            if let Some(first) = clauses.first_mut() {
                *first = format!("if {condition}, {first}");
            }
        }
    }
}

/// Whether `condition` is that the permanents you control have all five colors among them.
fn is_each_color_you_control(condition: crate::Condition) -> bool {
    let crate::Condition::Compare(
        crate::Amount::Distinct(crate::Quality::Color, among),
        crate::Comparison::AtLeast,
        crate::Amount::Fixed(5),
    ) = condition
    else {
        return false;
    };
    *among
        == Objects::All {
            zone: crate::Zone::Battlefield,
            filter: Filter::Whose(&crate::Players::You),
        }
}
