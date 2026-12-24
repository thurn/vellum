// Generated from the card store by `just card header`: notes go below the end marker.
//! Herald of Dromoka {1}{W}
//! Creature — Human Warrior, 2/2
//!
//! Vigilance
//! Other Warrior creatures you control have vigilance.
// End of the generated card header.
// Phase draft bff024c97741: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeraldOfDromoka
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Warrior),
        ]))),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::VIGILANCE)],
    })])
    .card();
