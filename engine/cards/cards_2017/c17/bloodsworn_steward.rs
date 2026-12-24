// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodsworn Steward {2}{R}{R}
//! Creature — Vampire Knight, 4/4
//!
//! Flying
//! Commander creatures you control get +2/+2 and have haste.
// End of the generated card header.
// Provisional (unread 558d600e5735, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodswornSteward
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Commander,
        ])),
        condition: None,
        modifications: &[
            Modification::ModifyPt(2, 2),
            Modification::AddKeywords(Keywords::HASTE),
        ],
    })])
    .card();
