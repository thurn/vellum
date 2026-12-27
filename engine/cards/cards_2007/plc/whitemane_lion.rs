// Generated from the card store by `just card header`: notes go below the end marker.
//! Whitemane Lion {1}{W}
//! Creature — Cat, 2/2
//!
//! Flash
//! When this creature enters, return a creature you control to its owner's hand.
// End of the generated card header.
// Provisional (unread 7c8308091dd5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WhitemaneLion
    .keywords(Keywords::FLASH)
    .abilities(&[when_enters(&sequence(&[
        choose(
            you(),
            cards_in(Zone::Battlefield, &you(), Filter::Types(Types::CREATURE)),
            Prompt::new(Purpose::Choose)
                .most(1)
                .places(Place::Hand, Place::None),
        ),
        return_to_hand(those()),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
