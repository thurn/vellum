// Generated from the card store by `just card header`: notes go below the end marker.
//! Street Riot {4}{R}
//! Enchantment
//!
//! During your turn, creatures you control get +1/+0 and have trample.
// End of the generated card header.
// Provisional (unread 67e663e229f2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StreetRiot
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        condition: Some(Condition::TurnOf(Players::You)),
        modifications: &[
            Modification::ModifyPt(1, 0),
            Modification::AddKeywords(Keywords::TRAMPLE),
        ],
    })])
    .card();
