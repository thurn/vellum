// Generated from the card store by `just card header`: notes go below the end marker.
//! Lithoform Blight {1}{B}
//! Enchantment — Aura
//!
//! Enchant land
//! When this Aura enters, draw a card.
//! Enchanted land loses all land types and abilities and has "{T}: Add {C}" and "{T}, Pay 1 life:
//! Add one mana of any color."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LithoformBlight
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        when_enters(&draw(you(), 1)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::LoseLandTypes,
                Modification::LoseAllAbilities,
                Modification::grant(0),
                Modification::grant(1),
            ],
        }),
    ])
    .grants(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::mana(
            Cost::of_parts(&[CostPart::TAP, CostPart::Life(1)]),
            ManaSet::any_color(1),
        ),
    ])
    .card();
