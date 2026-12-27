// Generated from the card store by `just card header`: notes go below the end marker.
//! Havengul Skaab {5}{U}
//! Creature — Zombie Horror, 4/5
//!
//! Whenever this creature attacks, return another creature you control to its owner's hand.
// End of the generated card header.
// Provisional (unread 237fdc4b97f7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HavengulSkaab
    .abilities(&[whenever_attacks(&sequence(&[
        choose(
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
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
