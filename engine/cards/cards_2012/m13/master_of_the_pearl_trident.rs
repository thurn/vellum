// Generated from the card store by `just card header`: notes go below the end marker.
//! Master of the Pearl Trident {U}{U}
//! Creature — Merfolk, 2/2
//!
//! Other Merfolk creatures you control get +1/+1 and have islandwalk. (They can't be blocked as
//! long as defending player controls an Island.)
// End of the generated card header.
// Phase draft 20deae112e4e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MasterOfThePearlTrident
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Merfolk),
        ]))),
        condition: None,
        modifications: &[
            Modification::ModifyPt(1, 1),
            Modification::AddKeywords(Keywords::ISLANDWALK),
        ],
    })])
    .card();
