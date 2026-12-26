// Generated from the card store by `just card header`: notes go below the end marker.
//! Runaway Trash-Bot {3}
//! Artifact Creature — Construct, 0/4
//!
//! Trample
//! This creature gets +1/+0 for each artifact and/or enchantment card in your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RunawayTrashBot
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::pt_by(
            &Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::ARTIFACT.union(Types::ENCHANTMENT)),
            )),
            &Amount::Fixed(0),
            PtSigns::Plus,
        )],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
