// Generated from the card store by `just card header`: notes go below the end marker.
//! Dokuchi Shadow-Walker {4}{B}{B}
//! Creature — Ogre Ninja, 5/5
//!
//! Ninjutsu {3}{B} ({3}{B}, Return an unblocked attacker you control to hand: Put this card onto
//! the battlefield from your hand tapped and attacking.)
// End of the generated card header.
// Provisional (unread 5d7df1aa350b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DokuchiShadowWalker
    .abilities(&[Ability::ninjutsu(mana("{3}{B}"))])
    .card();
