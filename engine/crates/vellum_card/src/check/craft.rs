//! Craft ([`Ability::craft`]): its ability has the shape the rules give it, and its materials
//! ([`CostPart::Materials`]) are paid in no other cost. Also the mana ability that reads the
//! colors of the materials one by one ([`Kinds::IfExiledWithThis`]).

use super::{Checked, Malformed};
use crate::ability::Ability;
use crate::cost::{CostPart, Measure};
use crate::definition::Face;
use crate::effect::Amount;
use crate::mana::Kinds;

/// Whether every craft ability of `face` has its shape, and no other ability's cost exiles
/// materials ([`Malformed::Craft`]).
pub(super) const fn face(face: &Face) -> Checked {
    let abilities = face.abilities;
    let mut i = 0;
    while i < abilities.len() {
        let ability = &abilities[i];
        let fits = if ability.is_craft() {
            ability.is_well_formed_craft() && counts_its_materials(ability)
        } else {
            !has_materials(ability)
        };
        if !fits {
            return Err(Malformed::Craft);
        }
        if !names_every_color(ability) {
            return Err(Malformed::EachExiledColor);
        }
        if !super::target_amounts::graveyard_kinds_printed(ability) {
            return Err(Malformed::NotYet(
                "mana of the colors of graveyard cards picked by more than their type line",
            ));
        }
        i += 1;
    }
    Ok(())
}

/// Whether the materials of `ability`, a craft ability, are of a number of kinds the rules
/// match objects to ([`Measure::EachOf`]), or at least two that share a card type
/// ([`Measure::SharedCardType`]). True of materials with any other measure.
const fn counts_its_materials(ability: &Ability) -> bool {
    let Some(materials) = ability.craft_materials() else {
        return true;
    };
    if let Measure::EachOf(filters) = materials.measure {
        2 <= filters.len() && filters.len() <= Measure::MOST_OF_EACH
    } else if let Measure::SharedCardType(n) = materials.measure {
        n >= 2
    } else {
        true
    }
}

/// Whether the product of `ability` has no [`Kinds::IfExiledWithThis`], or is one mana of each
/// of the five colors in order, the one sentence that says such terms.
const fn names_every_color(ability: &Ability) -> bool {
    let terms = ability.product();
    let mut said = 0;
    let mut in_order = terms.len() == 5;
    let mut i = 0;
    while i < terms.len() {
        if let Kinds::IfExiledWithThis(color) = terms[i].kinds {
            said += 1;
            in_order =
                in_order && color.index() == i && matches!(terms[i].amount, Amount::Fixed(1));
        }
        i += 1;
    }
    said == 0 || (in_order && said == 5)
}

/// Whether the cost of `ability` has a [`CostPart::Materials`].
const fn has_materials(ability: &Ability) -> bool {
    let parts = ability.cost().parts();
    let mut i = 0;
    while i < parts.len() {
        if matches!(parts[i], CostPart::Materials(_)) {
            return true;
        }
        i += 1;
    }
    false
}
