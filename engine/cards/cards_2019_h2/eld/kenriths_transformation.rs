// Generated from the card store by `just card header`: notes go below the end marker.
//! Kenrith's Transformation {1}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, draw a card.
//! Enchanted creature loses all abilities and is a green Elk creature with base power and toughness
//! 3/3. (It loses all other card types and creature types.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KenrithsTransformation
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&draw(you(), 1)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::LoseAllAbilities,
                Modification::SetTypes(Types::CREATURE),
                Modification::SetColors(Colors::GREEN),
                Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
                Modification::SetSubtype(Subtype::Elk),
            ],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
