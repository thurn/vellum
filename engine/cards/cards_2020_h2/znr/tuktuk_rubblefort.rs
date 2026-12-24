// Generated from the card store by `just card header`: notes go below the end marker.
//! Tuktuk Rubblefort {2}{R}
//! Creature — Wall, 0/3
//!
//! Defender, reach
//! Creatures you control have haste.
// End of the generated card header.
// Provisional (unread 528be9f6cec0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TuktukRubblefort
    .keywords(Keywords::DEFENDER.union(Keywords::REACH))
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::HASTE)],
    })])
    .card();
