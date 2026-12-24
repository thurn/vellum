// Generated from the card store by `just card header`: notes go below the end marker.
//! Arcanist's Owl {W/U}{W/U}{W/U}{W/U}
//! Artifact Creature — Bird, 3/3
//!
//! Flying
//! When this creature enters, look at the top four cards of your library. You may reveal an
//! artifact or enchantment card from among them and put it into your hand. Put the rest on the
//! bottom of your library in a random order.
// End of the generated card header.
// Provisional (unread e8730bba4749, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArcanistsOwl
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&dig(
        you(),
        4,
        Taken::Choose(&may_reveal_into_hand(Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Types(Types::ENCHANTMENT),
        ]))),
        LibraryOrder::Random,
    ))])
    .card();
