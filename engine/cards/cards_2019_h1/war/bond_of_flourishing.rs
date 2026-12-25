// Generated from the card store by `just card header`: notes go below the end marker.
//! Bond of Flourishing {1}{G}
//! Sorcery
//!
//! Look at the top three cards of your library. You may reveal a permanent card from among them and
//! put it into your hand. Put the rest on the bottom of your library in any order. You gain 3 life.
// End of the generated card header.
// Provisional (unread 4a50d4aa6761, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BondOfFlourishing
    .abilities(&[Ability::spell().effect(&sequence(&[
        dig(
            you(),
            3,
            Taken::Choose(&may_reveal_into_hand(Filter::Types(Types::PERMANENT))),
            LibraryOrder::Any,
        ),
        gain_life(you(), 3),
    ]))])
    .card();
