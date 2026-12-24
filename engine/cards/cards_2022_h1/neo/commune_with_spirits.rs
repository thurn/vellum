// Generated from the card store by `just card header`: notes go below the end marker.
//! Commune with Spirits {G}
//! Sorcery
//!
//! Look at the top four cards of your library. You may reveal an enchantment or land card from
//! among them and put it into your hand. Put the rest on the bottom of your library in a random
//! order.
// End of the generated card header.
// Provisional (unread 5d48ba30cd38, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CommuneWithSpirits
    .abilities(&[Ability::spell().effect(&dig(
        you(),
        4,
        Taken::Choose(&may_reveal_into_hand(Filter::AnyOf(&[
            Filter::Types(Types::ENCHANTMENT),
            Filter::Types(Types::LAND),
        ]))),
        LibraryOrder::Random,
    ))])
    .card();
