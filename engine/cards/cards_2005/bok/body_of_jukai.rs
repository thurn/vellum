// Generated from the card store by `just card header`: notes go below the end marker.
//! Body of Jukai {7}{G}{G}
//! Creature — Spirit, 8/5
//!
//! Trample
//! Soulshift 8 (When this creature dies, you may return target Spirit card with mana value 8 or
//! less from your graveyard to your hand.)
// End of the generated card header.
// Provisional (unread b8b21fed19f9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BodyOfJukai
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::soulshift(8)])
    .card();
