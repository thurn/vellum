// Generated from the card store by `just card header`: notes go below the end marker.
//! Kami of Lunacy {4}{B}{B}
//! Creature — Spirit, 4/1
//!
//! Flying
//! Soulshift 5 (When this creature dies, you may return target Spirit card with mana value 5 or
//! less from your graveyard to your hand.)
// End of the generated card header.
// Provisional (unread ef86f11919a1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KamiOfLunacy
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::soulshift(5)])
    .card();
