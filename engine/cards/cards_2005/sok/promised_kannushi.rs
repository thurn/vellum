// Generated from the card store by `just card header`: notes go below the end marker.
//! Promised Kannushi {G}
//! Creature — Human Druid, 1/1
//!
//! Soulshift 7 (When this creature dies, you may return target Spirit card with mana value 7 or
//! less from your graveyard to your hand.)
// End of the generated card header.
// Provisional (unread ca58f187e0cb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PromisedKannushi
    .abilities(&[Ability::soulshift(7)])
    .card();
