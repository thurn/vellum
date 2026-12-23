// Generated from the card store by `just card header`: notes go below the end marker.
//! Casey Jones, Jury-Rig Justiciar {1}{R}
//! Legendary Creature — Human Berserker, 2/1
//!
//! Haste
//! When Casey Jones enters, look at the top four cards of your library. You may reveal an artifact
//! card from among them and put it into your hand. Put the rest on the bottom of your library in a
//! random order.
// End of the generated card header.
// Phase draft d6b34d09614b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CaseyJonesJuryRigJusticiar
    .keywords(Keywords::HASTE)
    .abilities(&[when_enters(&dig(
        you(),
        4,
        Taken::Choose(&may_reveal_into_hand(Filter::Types(Types::ARTIFACT))),
        LibraryOrder::Random,
    ))])
    .card();
