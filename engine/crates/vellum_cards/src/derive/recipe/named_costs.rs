//! Openings for a card that changes what spells with a chosen name cost.

use vellum_card::{Ability, ChosenKind, Filter, Governed, Rewrite, SpellCost};

use super::{Recipe, players};

/// Exercises a named cost after the spell enters and its controller chooses the name.
pub(super) fn named_cost_recipes(abilities: &[Ability], recipes: &mut Vec<Recipe>) {
    if !abilities.iter().any(|ability| {
        ability.replacement().is_some_and(|replacement| {
            matches!(
                replacement.rewrite,
                Rewrite::Choose(ChosenKind::CardName, None)
            )
        })
    }) {
        return;
    }
    for rule in abilities.iter().filter_map(Ability::rule) {
        if let Governed::SpellCosts {
            spells: Filter::Chosen(ChosenKind::CardName),
            change,
            ..
        } = rule.what
        {
            let extra = match change {
                SpellCost::More(n) | SpellCost::AtLeast(n) => n,
                SpellCost::Less(_)
                | SpellCost::LessForKind(..)
                | SpellCost::LessForBuyback(_)
                | SpellCost::MoreForKind(..)
                | SpellCost::LessBy(_)
                | SpellCost::LessByForKind(..)
                | SpellCost::LessByItsOwn(_)
                | SpellCost::NextLessBy(_)
                | SpellCost::NextUndaunted
                | SpellCost::NextAffinity(_)
                | SpellCost::LessMana(_)
                | SpellCost::LessColoredMana(_)
                | SpellCost::MoreColoredMana(_)
                | SpellCost::LessManaForEach(_)
                | SpellCost::LessPerSharedCardType(_)
                | SpellCost::LessPerChosenColor
                | SpellCost::MoreBy(_)
                | SpellCost::MoreOffTurn(_)
                | SpellCost::PerExtraTarget(_)
                | SpellCost::PartPerSymbol(..)
                | SpellCost::Life(_)
                | SpellCost::LifePerTarget(_)
                | SpellCost::LessPerTarget(_)
                | SpellCost::LessPerCreatureTarget(_)
                | SpellCost::LessPerSameNameInGraveyard { .. }
                | SpellCost::MorePerTarget(_)
                | SpellCost::LessIfTargetController { .. } => 0,
            };
            for &player in players(rule.players) {
                for named in [true, false] {
                    recipes.push(Recipe::CastAfterNaming {
                        player,
                        extra,
                        named,
                    });
                }
            }
        }
    }
}
