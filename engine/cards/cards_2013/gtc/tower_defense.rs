// Generated from the card store by `just card header`: notes go below the end marker.
//! Tower Defense {1}{G}
//! Instant
//!
//! Creatures you control get +0/+5 and gain reach until end of turn.
// End of the generated card header.
// Phase draft 4adc9d923869: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
