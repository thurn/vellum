// Generated from the card store by `just card header`: notes go below the end marker.
//! Preposterous Proportions {5}{G}{G}
//! Sorcery
//!
//! Creatures you control get +10/+10 and gain vigilance until end of turn.
// End of the generated card header.
// Phase draft f42eaa102b4a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PreposterousProportions
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        &[
            Modification::ModifyPt(10, 10),
            Modification::AddKeywords(Keywords::VIGILANCE),
        ],
        Duration::EndOfTurn,
    ))])
    .card();
