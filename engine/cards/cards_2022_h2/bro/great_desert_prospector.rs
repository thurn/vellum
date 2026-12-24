// Generated from the card store by `just card header`: notes go below the end marker.
//! Great Desert Prospector {4}{W}
//! Creature — Human Artificer, 3/2
//!
//! When this creature enters, create a tapped Powerstone token for each other creature you control.
//! (They're artifacts with "{T}: Add {C}. This mana can't be spent to cast a nonartifact spell.")
// End of the generated card header.
// Provisional (unread 3ce777d9e335, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::POWERSTONE;

pub static CARD: CardDef = Printed::GreatDesertProspector
    .abilities(&[when_enters(&create_tokens_arriving(
        you(),
        &POWERSTONE,
        Amount::Count(&Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])))),
        Arrival::TAPPED,
    ))])
    .card()
    .creating(&[&POWERSTONE]);
