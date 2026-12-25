// Generated from the card store by `just card header`: notes go below the end marker.
//! Loxodon Sergeant {3}{W}
//! Creature — Elephant Soldier, 3/3
//!
//! Vigilance
//! When this creature enters, other creatures you control gain vigilance until end of turn.
// End of the generated card header.
// Provisional (unread 450443ba2925, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LoxodonSergeant
    .keywords(Keywords::VIGILANCE)
    .abilities(&[when_enters(&modify(
        Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        &[Modification::AddKeywords(Keywords::VIGILANCE)],
        Duration::EndOfTurn,
    ))])
    .card();
