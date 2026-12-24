// Generated from the card store by `just card header`: notes go below the end marker.
//! Dusyut Earthcarver {5}{G}
//! Creature — Elephant Druid, 4/4
//!
//! Reach
//! When this creature enters, it endures 3. (Put three +1/+1 counters on it or create a 3/3 white
//! Spirit creature token.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{ENDURING_SPIRIT, endure};

pub static CARD: CardDef = Printed::DusyutEarthcarver
    .keywords(Keywords::REACH)
    .abilities(&[when_enters(&Effect::Keyword(&endure(
        this(),
        Amount::Fixed(3),
    )))])
    .card()
    .creating(&[&ENDURING_SPIRIT]);
