// Generated from the card store by `just card header`: notes go below the end marker.
//! Blade-Blizzard Kitsune {2}{W}
//! Creature — Fox Ninja, 2/2
//!
//! Ninjutsu {3}{W} ({3}{W}, Return an unblocked attacker you control to hand: Put this card onto
//! the battlefield from your hand tapped and attacking.)
//! Double strike
// End of the generated card header.
// Provisional (unread 1afb036f91de, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BladeBlizzardKitsune
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[Ability::ninjutsu(mana("{3}{W}"))])
    .card();
