// Generated from the card store by `just card header`: notes go below the end marker.
//! Hell Swarm {B}
//! Instant
//!
//! All creatures get -1/-0 until end of turn.
// End of the generated card header.
// Provisional (unread d042c151c9e8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HellSwarm
    .abilities(&[Ability::spell().effect(&modify(
        permanents(Filter::Types(Types::CREATURE)),
        &[Modification::ModifyPt(-1, 0)],
        Duration::EndOfTurn,
    ))])
    .card();
