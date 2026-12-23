// Generated from the card store by `just card header`: notes go below the end marker.
//! Murasa Behemoth {4}{G}{G}
//! Creature — Beast, 5/5
//!
//! Trample
//! This creature gets +3/+3 as long as there is a land card in your graveyard.
// End of the generated card header.
// Phase draft fba2797706b6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MurasaBehemoth
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::LAND),
            )),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[Modification::ModifyPt(3, 3)],
    })])
    .card();
