// Generated from the card store by `just card header`: notes go below the end marker.
//! Vine Kami {6}{G}
//! Creature — Spirit, 4/4
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Soulshift 6 (When this creature dies, you may return target Spirit card with mana value 6 or
//! less from your graveyard to your hand.)
// End of the generated card header.
// Provisional (unread 0bae184fb7cc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VineKami
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::soulshift(6)])
    .card();
