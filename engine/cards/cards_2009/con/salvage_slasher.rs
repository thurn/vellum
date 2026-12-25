// Generated from the card store by `just card header`: notes go below the end marker.
//! Salvage Slasher {1}{B}
//! Artifact Creature — Human Rogue, 1/1
//!
//! This creature gets +1/+0 for each artifact card in your graveyard.
// End of the generated card header.
// Provisional (unread e4e7632734f4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SalvageSlasher
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::pt_by(
            &Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::ARTIFACT),
            )),
            &Amount::Fixed(0),
            PtSigns::Plus,
        )],
    })])
    .card();
