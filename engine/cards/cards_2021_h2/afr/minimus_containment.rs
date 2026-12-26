// Generated from the card store by `just card header`: notes go below the end marker.
//! Minimus Containment {2}{W}
//! Enchantment — Aura
//!
//! Enchant nonland permanent
//! Enchanted permanent is a Treasure artifact with "{T}, Sacrifice this artifact: Add one mana of
//! any color," and it loses all other abilities. (If it was a creature, it's no longer a creature.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// What a static ability of the Aura does to the permanent it enchants.
const fn enchanted(modifications: &'static [Modification]) -> LayerSpec {
    LayerSpec {
        affected: Objects::AttachedTo,
        condition: None,
        modifications,
    }
}

pub static CARD: CardDef = Printed::MinimusContainment
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(nonland())),
        Ability::static_ability(&enchanted(&[
            Modification::SetTypes(Types::ARTIFACT),
            Modification::SetSubtype(Subtype::Treasure),
            Modification::LoseAllAbilities,
            Modification::grant(0),
        ])),
    ])
    // A Treasure's "{T}, Sacrifice this artifact: Add one mana of any color."
    .grants(&[Ability::mana(
        Cost::of_parts(&[CostPart::TAP, CostPart::SACRIFICE]),
        ManaSet {
            colors: 0b1_1111,
            amount: 1,
        },
    )])
    .card();
