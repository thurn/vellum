// Generated from the card store by `just card header`: notes go below the end marker.
//! Sinkhole Surveyor {1}{B}
//! Creature — Bird Scout, 1/3
//!
//! Flying
//! Whenever this creature attacks, you lose 1 life and this creature endures 1. (Put a +1/+1
//! counter on it or create a 1/1 white Spirit creature token.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{ENDURING_SPIRIT, endure};

pub static CARD: CardDef = Printed::SinkholeSurveyor
    .keywords(Keywords::FLYING)
    .abilities(&[whenever_attacks(&sequence(&[
        lose_life(you(), 1),
        Effect::Keyword(&endure(this(), Amount::Fixed(1))),
    ]))])
    .card()
    .creating(&[&ENDURING_SPIRIT]);
