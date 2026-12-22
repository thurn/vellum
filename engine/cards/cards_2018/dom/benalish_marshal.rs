// Generated from the card store by `just card header`: notes go below the end marker.
//! Benalish Marshal {W}{W}{W}
//! Creature — Human Knight, 3/3
//!
//! Other creatures you control get +1/+1.
// End of the generated card header.
// Phase draft bf5ef35ff7a5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BenalishMarshal
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 1)],
    })])
    .card();
