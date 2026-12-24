// Generated from the card store by `just card header`: notes go below the end marker.
//! Kin-Tree Nurturer {2}{B}
//! Creature — Human Druid, 2/1
//!
//! Lifelink
//! When this creature enters, it endures 1. (Put a +1/+1 counter on it or create a 1/1 white Spirit
//! creature token.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{ENDURING_SPIRIT, endure};

pub static CARD: CardDef = Printed::KinTreeNurturer
    .keywords(Keywords::LIFELINK)
    .abilities(&[when_enters(&Effect::Keyword(&endure(
        this(),
        Amount::Fixed(1),
    )))])
    .card()
    .creating(&[&ENDURING_SPIRIT]);
