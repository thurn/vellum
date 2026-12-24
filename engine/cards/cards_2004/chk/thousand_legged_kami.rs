// Generated from the card store by `just card header`: notes go below the end marker.
//! Thousand-legged Kami {6}{G}{G}
//! Creature — Spirit, 6/6
//!
//! Soulshift 7 (When this creature dies, you may return target Spirit card with mana value 7 or
//! less from your graveyard to your hand.)
// End of the generated card header.
// Provisional (unread c5fc8ebc24e4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThousandLeggedKami
    .abilities(&[Ability::soulshift(7)])
    .card();
