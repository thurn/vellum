// Generated from the card store by `just card header`: notes go below the end marker.
//! Adventurous Impulse {G}
//! Sorcery
//!
//! Look at the top three cards of your library. You may reveal a creature or land card from among
//! them and put it into your hand. Put the rest on the bottom of your library in any order.
// End of the generated card header.
// Provisional (unread dd705c9bcadc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AdventurousImpulse
    .abilities(&[Ability::spell().effect(&dig(
        you(),
        3,
        Taken::Choose(&may_reveal_into_hand(Filter::AnyOf(&[
            Filter::Types(Types::CREATURE),
            Filter::Types(Types::LAND),
        ]))),
        LibraryOrder::Any,
    ))])
    .card();
