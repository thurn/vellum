// Generated from the card store by `just card header`: notes go below the end marker.
//! Cowabunga! {G}
//! Sorcery
//!
//! Look at the top four cards of your library. You may reveal a Mutant, Ninja, Turtle, or land card
//! from among them and put it into your hand. Put the rest on the bottom of your library in a
//! random order.
// End of the generated card header.
// Provisional (unread a6c47e545dcd, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Cowabunga
    .abilities(&[Ability::spell().effect(&dig(
        you(),
        4,
        Taken::Choose(&may_reveal_into_hand(Filter::AnyOf(&[
            Filter::Subtype(Subtype::Mutant),
            Filter::Subtype(Subtype::Ninja),
            Filter::Subtype(Subtype::Turtle),
            Filter::Types(Types::LAND),
        ]))),
        LibraryOrder::Random,
    ))])
    .card();
