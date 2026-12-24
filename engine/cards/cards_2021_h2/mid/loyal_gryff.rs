// Generated from the card store by `just card header`: notes go below the end marker.
//! Loyal Gryff {2}{W}
//! Creature — Hippogriff, 2/2
//!
//! Flash
//! Flying
//! When this creature enters, you may return another creature you control to its owner's hand.
// End of the generated card header.
// Provisional (unread ef9736f6e00f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LoyalGryff
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[when_enters(&sequence(&[
        may_choose(
            you(),
            Objects::Other(&cards_in(
                Zone::Battlefield,
                &you(),
                Filter::Types(Types::CREATURE),
            )),
            Prompt::new(Purpose::Choose)
                .most(1)
                .places(Place::Hand, Place::None),
        ),
        return_to_hand(those()),
    ]))])
    .card();
