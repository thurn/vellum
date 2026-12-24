// Generated from the card store by `just card header`: notes go below the end marker.
//! Self-Assembler {5}
//! Artifact Creature — Assembly-Worker, 4/4
//!
//! When this creature enters, you may search your library for an Assembly-Worker creature card,
//! reveal it, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread 5ae73b6b1a4a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SelfAssembler
    .abilities(&[when_enters(&may(
        you(),
        &search(
            you(),
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::AssemblyWorker),
            ]),
            Found::RevealToHand,
        ),
    ))])
    .card();
