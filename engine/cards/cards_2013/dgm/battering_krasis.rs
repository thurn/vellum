// Generated from the card store by `just card header`: notes go below the end marker.
//! Battering Krasis {2}{G}
//! Creature — Shark Beast, 2/1
//!
//! Trample
//! Evolve (Whenever a creature you control enters, if that creature has greater power or toughness
//! than this creature, put a +1/+1 counter on this creature.)
// End of the generated card header.
// Provisional (unread 4ba8aae037cc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BatteringKrasis
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::evolve()])
    .card();
