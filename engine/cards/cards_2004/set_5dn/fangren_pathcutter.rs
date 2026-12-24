// Generated from the card store by `just card header`: notes go below the end marker.
//! Fangren Pathcutter {4}{G}{G}
//! Creature — Beast, 4/6
//!
//! Whenever this creature attacks, attacking creatures gain trample until end of turn.
// End of the generated card header.
// Provisional (unread 37c941a4ae9a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FangrenPathcutter
    .abilities(&[whenever_attacks(&modify(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Attacking,
        ])),
        &[Modification::AddKeywords(Keywords::TRAMPLE)],
        Duration::EndOfTurn,
    ))])
    .card();
