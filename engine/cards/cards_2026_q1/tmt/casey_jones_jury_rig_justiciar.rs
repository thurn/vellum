// Generated from the card store by `just card header`: notes go below the end marker.
//! Casey Jones, Jury-Rig Justiciar {1}{R}
//! Legendary Creature — Human Berserker, 2/1
//!
//! Haste
//! When Casey Jones enters, look at the top four cards of your library. You may reveal an artifact
//! card from among them and put it into your hand. Put the rest on the bottom of your library in a
//! random order.
// End of the generated card header.
// Provisional (unread d6b34d09614b, rulings, ui): `just set debt` says what is left to settle.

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
