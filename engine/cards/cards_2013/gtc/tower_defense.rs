// Generated from the card store by `just card header`: notes go below the end marker.
//! Tower Defense {1}{G}
//! Instant
//!
//! Creatures you control get +0/+5 and gain reach until end of turn.
// End of the generated card header.
// Provisional (unread 4adc9d923869, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TowerDefense
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[
            Modification::ModifyPt(0, 5),
            Modification::AddKeywords(Keywords::REACH),
        ],
        Duration::EndOfTurn,
    ))])
    .card();
