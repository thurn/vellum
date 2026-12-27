//! Which spells may say what mana pays for their {X}.
//!
//! Implements: none. Checks whether the engine supports the costs in a card definition.

use vellum_card::{AbilityKind, CostPart, Face};

/// Whether `part` is the "Spend only [color] mana on X." of a spell of `face` that the casting steps
/// obey. One restriction governs every {X} of the mana cost (see CR 107.3a). The steps read no {X} of
/// a casting option for it, and a modal spell chooses its modes by a total that doesn't have it.
pub(super) fn pays(face: &Face, part: &CostPart) -> bool {
    let is_restriction = |part: &&CostPart| matches!(part, CostPart::SpendOnlyOnX(_));
    let modal = |ability: &vellum_card::Ability| {
        ability.kind() == AbilityKind::Spell && ability.modes().is_some()
    };
    matches!(part, CostPart::SpendOnlyOnX(_))
        && face.cost.x > 0
        && face.additional_cost.iter().filter(is_restriction).count() == 1
        && !(face.casting.iter())
            .any(|option| option.cost().x > 0 || option.parts().iter().any(|p| is_restriction(&p)))
        && !face.abilities.iter().any(modal)
}
