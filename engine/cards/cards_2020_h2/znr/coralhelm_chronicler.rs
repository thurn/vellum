// Generated from the card store by `just card header`: notes go below the end marker.
//! Coralhelm Chronicler {2}{U}
//! Creature — Merfolk Wizard, 2/2
//!
//! Whenever you cast a kicked spell, draw a card, then discard a card.
//! When this creature enters, look at the top five cards of your library. You may reveal a card
//! with a kicker ability from among them and put it into your hand. Put the rest on the bottom of
//! your library in a random order.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CoralhelmChronicler
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::WasKicked))
            .effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
        when_enters(&dig(
            you(),
            5,
            Taken::Choose(&may_reveal_into_hand(Filter::HasKicker)),
            LibraryOrder::Random,
        )),
    ])
    .card();
