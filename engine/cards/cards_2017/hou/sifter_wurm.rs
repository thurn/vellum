// Generated from the card store by `just card header`: notes go below the end marker.
//! Sifter Wurm {5}{G}{G}
//! Creature — Wurm, 7/7
//!
//! Trample
//! When this creature enters, scry 3, then reveal the top card of your library. You gain life equal
//! to that card's mana value.
// End of the generated card header.
// Provisional (unread b53bcebcc411, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SifterWurm
    .keywords(Keywords::TRAMPLE)
    .abilities(&[when_enters(&sequence(&[
        scry(you(), 3),
        reveal(top_of_library(&you(), 1)),
        Effect::GainLife {
            player: you(),
            amount: Amount::ManaValue(those()),
        },
    ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Then, Join::Stop])
        .refers(&[(1, Reference::That(ReferenceNoun::Card))])])
    .card();
