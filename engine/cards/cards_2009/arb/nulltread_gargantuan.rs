// Generated from the card store by `just card header`: notes go below the end marker.
//! Nulltread Gargantuan {1}{G}{U}
//! Creature — Beast, 5/6
//!
//! When this creature enters, put a creature you control on top of its owner's library.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NulltreadGargantuan
    .abilities(&[when_enters(&sequence(&[
        choose(
            you(),
            cards_in(Zone::Battlefield, &you(), Filter::Types(Types::CREATURE)),
            Prompt::new(Purpose::Choose)
                .most(1)
                .places(Place::Top, Place::None),
        ),
        put_into_library(those(), LibraryPosition::Top),
    ]))])
    .card();
