// Generated from the card store by `just card header`: notes go below the end marker.
//! Thundering Ceratok {4}{G}
//! Creature — Rhino, 4/5
//!
//! Trample
//! When this creature enters, other creatures you control gain trample until end of turn.
// End of the generated card header.
// Provisional (unread 025777c833f0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThunderingCeratok
    .keywords(Keywords::TRAMPLE)
    .abilities(&[when_enters(&modify(
        Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        &[Modification::AddKeywords(Keywords::TRAMPLE)],
        Duration::EndOfTurn,
    ))])
    .card();
