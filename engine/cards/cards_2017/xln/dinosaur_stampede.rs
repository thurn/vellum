// Generated from the card store by `just card header`: notes go below the end marker.
//! Dinosaur Stampede {2}{R}
//! Instant
//!
//! Attacking creatures get +2/+0 until end of turn. Dinosaurs you control gain trample until end of
//! turn.
// End of the generated card header.
// Phase draft 8eeb6d67bb34: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DinosaurStampede
    .abilities(&[Ability::spell().effect(&sequence(&[
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Attacking,
            ])),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        ),
        modify(
            permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Dinosaur),
            ])),
            &[Modification::AddKeywords(Keywords::TRAMPLE)],
            Duration::EndOfTurn,
        ),
    ]))])
    .card();
