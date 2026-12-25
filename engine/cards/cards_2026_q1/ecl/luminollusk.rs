// Generated from the card store by `just card header`: notes go below the end marker.
//! Luminollusk {3}{G}
//! Creature — Elemental, 2/4
//!
//! Deathtouch
//! Vivid — When this creature enters, you gain life equal to the number of colors among permanents
//! you control.
// End of the generated card header.
// Provisional (unread de48aae9413a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Luminollusk
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[when_enters(&Effect::GainLife {
        player: you(),
        amount: Amount::Distinct(Quality::Color, &permanents(Filter::Whose(&Players::You))),
    })])
    .flavor_words(&[FlavorWord::new(0, "Vivid")])
    .card();
