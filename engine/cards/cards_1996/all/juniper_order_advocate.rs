// Generated from the card store by `just card header`: notes go below the end marker.
//! Juniper Order Advocate {2}{W}
//! Creature — Human Knight, 1/2
//!
//! As long as this creature is untapped, green creatures you control get +1/+1.
// End of the generated card header.
// Phase draft e1d7b84de388: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JuniperOrderAdvocate
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Colors(Colors::GREEN),
        ])),
        condition: Some(Condition::Is(this(), Filter::Not(&Filter::Tapped))),
        modifications: &[Modification::ModifyPt(1, 1)],
    })])
    .card();
