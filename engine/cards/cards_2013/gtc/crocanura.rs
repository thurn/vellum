// Generated from the card store by `just card header`: notes go below the end marker.
//! Crocanura {2}{G}
//! Creature — Crocodile Frog, 1/3
//!
//! Reach (This creature can block creatures with flying.)
//! Evolve (Whenever a creature you control enters, if that creature has greater power or toughness
//! than this creature, put a +1/+1 counter on this creature.)
// End of the generated card header.
// Provisional (unread a5dc559f4f96, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Crocanura
    .keywords(Keywords::REACH)
    .abilities(&[Ability::evolve()])
    .card();
