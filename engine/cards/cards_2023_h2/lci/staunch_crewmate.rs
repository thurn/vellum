// Generated from the card store by `just card header`: notes go below the end marker.
//! Staunch Crewmate {1}{U}
//! Creature — Human Pirate, 2/1
//!
//! When this creature enters, look at the top four cards of your library. You may reveal an
//! artifact or Pirate card from among them and put it into your hand. Put the rest on the bottom of
//! your library in a random order.
// End of the generated card header.
// Provisional (unread 64c9ada7281a, proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StaunchCrewmate
    .abilities(&[when_enters(&dig(
        you(),
        4,
        Taken::Choose(&may_reveal_into_hand(Filter::AnyOf(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Subtype(Subtype::Pirate),
        ]))),
        LibraryOrder::Random,
    ))])
    .card();
