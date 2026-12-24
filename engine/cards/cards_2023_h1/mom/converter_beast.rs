// Generated from the card store by `just card header`: notes go below the end marker.
//! Converter Beast {3}{G}
//! Creature — Phyrexian Beast, 0/1
//!
//! When this creature enters, incubate 5. (Create an Incubator token with five +1/+1 counters on it
//! and "{2}: Transform this token." It transforms into a 0/0 Phyrexian artifact creature.)
// End of the generated card header.
// Provisional (unread 34779f5e3122, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConverterBeast
    .abilities(&[when_enters(&Effect::Keyword(&crate::tokens::incubate(
        Amount::Fixed(5),
    )))])
    .card()
    .creating(&[&crate::tokens::INCUBATOR]);
