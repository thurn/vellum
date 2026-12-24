// Generated from the card store by `just card header`: notes go below the end marker.
//! Meishin, the Mind Cage {4}{U}{U}{U}
//! Legendary Enchantment
//!
//! All creatures get -X/-0, where X is the number of cards in your hand.
// End of the generated card header.
// Phase draft 7bd6b1e70c35: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MeishinTheMindCage
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::Types(Types::CREATURE)),
        condition: None,
        modifications: &[Modification::pt_by(
            &Amount::Count(&hand_of(&Players::You)),
            &Amount::Fixed(0),
            PtSigns::Minus,
        )],
    })
    .where_x()])
    .card();
