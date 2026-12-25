// Generated from the card store by `just card header`: notes go below the end marker.
//! Zoetic Glyph {2}{U}
//! Enchantment — Aura
//!
//! Enchant artifact
//! Enchanted artifact is a Golem creature with base power and toughness 5/4 in addition to its
//! other types.
//! When this Aura is put into a graveyard from the battlefield, discover 3.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DISCOVER: Effect = discover!(Amount::Fixed(3));

pub static CARD: CardDef = Printed::ZoeticGlyph
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::ARTIFACT))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::AddTypes(Types::CREATURE),
                Modification::SetBasePt(&Amount::Fixed(5), &Amount::Fixed(4)),
                Modification::AddSubtype(Subtype::Golem),
            ],
        }),
        Ability::triggered(&Trigger::put_into_graveyard(
            Players::EachPlayer,
            Some(Zone::Battlefield),
        ))
        .effect(&DISCOVER),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
