// Generated from the card store by `just card header`: notes go below the end marker.
//! Oathsworn Giant {4}{W}{W}
//! Creature — Giant Soldier, 3/4
//!
//! Vigilance
//! Other creatures you control get +0/+2 and have vigilance.
// End of the generated card header.
// Provisional (unread 17b8db847b14, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OathswornGiant
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        condition: None,
        modifications: &[
            Modification::ModifyPt(0, 2),
            Modification::AddKeywords(Keywords::VIGILANCE),
        ],
    })])
    .card();
