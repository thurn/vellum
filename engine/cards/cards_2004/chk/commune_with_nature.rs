// Generated from the card store by `just card header`: notes go below the end marker.
//! Commune with Nature {G}
//! Sorcery
//!
//! Look at the top five cards of your library. You may reveal a creature card from among them and
//! put it into your hand. Put the rest on the bottom of your library in any order.
// End of the generated card header.
// Phase draft 4f3f784bb781: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CommuneWithNature
    .abilities(&[Ability::spell().effect(&dig(
        you(),
        5,
        Taken::Choose(&may_reveal_into_hand(Filter::Types(Types::CREATURE))),
        LibraryOrder::Any,
    ))])
    .card();
