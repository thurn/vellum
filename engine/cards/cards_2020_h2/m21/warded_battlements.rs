// Generated from the card store by `just card header`: notes go below the end marker.
//! Warded Battlements {2}{W}
//! Creature — Wall, 0/3
//!
//! Defender (This creature can't attack.)
//! Attacking creatures you control get +1/+0.
// End of the generated card header.
// Provisional (unread 3c2f4b24f339, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WardedBattlements
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Attacking,
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 0)],
    })])
    .card();
