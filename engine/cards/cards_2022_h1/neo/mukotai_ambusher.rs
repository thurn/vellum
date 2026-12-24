// Generated from the card store by `just card header`: notes go below the end marker.
//! Mukotai Ambusher {3}{B}
//! Artifact Creature — Rat Ninja, 3/2
//!
//! Ninjutsu {1}{B} ({1}{B}, Return an unblocked attacker you control to hand: Put this card onto
//! the battlefield from your hand tapped and attacking.)
//! Lifelink
// End of the generated card header.
// Provisional (unread 67b55c09d3b3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MukotaiAmbusher
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::ninjutsu(mana("{1}{B}"))])
    .card();
