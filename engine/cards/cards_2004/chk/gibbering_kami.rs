// Generated from the card store by `just card header`: notes go below the end marker.
//! Gibbering Kami {3}{B}
//! Creature — Spirit, 2/2
//!
//! Flying
//! Soulshift 3 (When this creature dies, you may return target Spirit card with mana value 3 or
//! less from your graveyard to your hand.)
// End of the generated card header.
// Provisional (unread 2fb25a952dc6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GibberingKami
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::soulshift(3)])
    .card();
