// Generated from the card store by `just card header`: notes go below the end marker.
//! Clinging Anemones {3}{U}
//! Creature — Jellyfish, 1/4
//!
//! Defender
//! Evolve (Whenever a creature you control enters, if that creature has greater power or toughness
//! than this creature, put a +1/+1 counter on this creature.)
// End of the generated card header.
// Provisional (unread bac9383cb0e3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ClingingAnemones
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::evolve()])
    .card();
