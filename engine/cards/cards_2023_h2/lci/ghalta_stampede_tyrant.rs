// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghalta, Stampede Tyrant {5}{G}{G}{G}
//! Legendary Creature — Elder Dinosaur, 12/12
//!
//! Trample
//! When Ghalta enters, put any number of creature cards from your hand onto the battlefield.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhaltaStampedeTyrant
    .keywords(Keywords::TRAMPLE)
    .abilities(&[when_enters(&sequence(&[
        may_choose_hidden(
            you(),
            cards_in(Zone::Hand, &you(), Filter::Types(Types::CREATURE)),
            Prompt::new(Purpose::Look)
                .any_number()
                .places(Place::Battlefield, Place::None),
        ),
        put_onto_battlefield(&onto_battlefield(those())),
    ]))])
    .card();
