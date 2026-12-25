// Generated from the card store by `just card header`: notes go below the end marker.
//! Stalwart Shield-Bearers {1}{W}
//! Creature — Human Soldier, 0/3
//!
//! Defender
//! Other creatures you control with defender get +0/+2.
// End of the generated card header.
// Provisional (unread 6d53faa8a8ea, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StalwartShieldBearers
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Keywords(Keywords::DEFENDER),
        ]))),
        condition: None,
        modifications: &[Modification::ModifyPt(0, 2)],
    })])
    .card();
