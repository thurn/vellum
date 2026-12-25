// Generated from the card store by `just card header`: notes go below the end marker.
//! Adventure Awaits {1}{G}
//! Sorcery
//!
//! Look at the top five cards of your library. You may reveal a creature card from among them and
//! put it into your hand. Put the rest on the bottom of your library in a random order. If you
//! didn't put a card into your hand this way, draw a card.
// End of the generated card header.
// Provisional (unread c7cf79f532f9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AdventureAwaits
    .abilities(&[Ability::spell().effect(&sequence(&[
        dig(
            you(),
            5,
            Taken::Choose(&may_reveal_into_hand(Filter::Types(Types::CREATURE))),
            LibraryOrder::Random,
        ),
        if_then(Condition::Not(&Condition::Did), &draw(you(), 1)),
    ]))])
    .card();
