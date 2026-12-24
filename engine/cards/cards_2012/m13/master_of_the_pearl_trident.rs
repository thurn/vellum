// Generated from the card store by `just card header`: notes go below the end marker.
//! Master of the Pearl Trident {U}{U}
//! Creature — Merfolk, 2/2
//!
//! Other Merfolk creatures you control get +1/+1 and have islandwalk. (They can't be blocked as
//! long as defending player controls an Island.)
// End of the generated card header.
// Provisional (unread 20deae112e4e, rulings, ui): `just set debt` says what is left to settle.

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
