// Generated from the card store by `just card header`: notes go below the end marker.
//! Ninja of the New Moon {3}{B}{B}
//! Creature — Spirit Ninja, 6/3
//!
//! Ninjutsu {3}{B} ({3}{B}, Return an unblocked attacker you control to hand: Put this card onto
//! the battlefield from your hand tapped and attacking.)
// End of the generated card header.
// Provisional (unread f748447f861d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NinjaOfTheNewMoon
    .abilities(&[Ability::ninjutsu(mana("{3}{B}"))])
    .card();
