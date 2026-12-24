// Generated from the card store by `just card header`: notes go below the end marker.
//! Commune with Dinosaurs {G}
//! Sorcery
//!
//! Look at the top five cards of your library. You may reveal a Dinosaur or land card from among
//! them and put it into your hand. Put the rest on the bottom of your library in any order.
// End of the generated card header.
// Provisional (unread 356887f7cfc9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CommuneWithDinosaurs
    .abilities(&[Ability::spell().effect(&dig(
        you(),
        5,
        Taken::Choose(&may_reveal_into_hand(Filter::AnyOf(&[
            Filter::Subtype(Subtype::Dinosaur),
            Filter::Types(Types::LAND),
        ]))),
        LibraryOrder::Any,
    ))])
    .card();
