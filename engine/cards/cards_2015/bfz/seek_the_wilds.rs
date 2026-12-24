// Generated from the card store by `just card header`: notes go below the end marker.
//! Seek the Wilds {1}{G}
//! Sorcery
//!
//! Look at the top four cards of your library. You may reveal a creature or land card from among
//! them and put it into your hand. Put the rest on the bottom of your library in any order.
// End of the generated card header.
// Provisional (unread 66a16512acad, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeekTheWilds
    .abilities(&[Ability::spell().effect(&dig(
        you(),
        4,
        Taken::Choose(&may_reveal_into_hand(Filter::AnyOf(&[
            Filter::Types(Types::CREATURE),
            Filter::Types(Types::LAND),
        ]))),
        LibraryOrder::Any,
    ))])
    .card();
