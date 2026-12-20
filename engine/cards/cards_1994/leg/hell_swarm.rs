// Generated from the card store by `just card header`: notes go below the end marker.
//! Hell Swarm {B}
//! Instant
//!
//! All creatures get -1/-0 until end of turn.
// End of the generated card header.
// Phase draft d042c151c9e8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HellSwarm
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::Types(Types::CREATURE)),
        &[Modification::ModifyPt(-1, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
