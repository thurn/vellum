// Generated from the card store by `just card header`: notes go below the end marker.
//! Crawling Filth {5}{B}
//! Creature — Spirit, 2/2
//!
//! Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
//! Soulshift 5 (When this creature dies, you may return target Spirit card with mana value 5 or
//! less from your graveyard to your hand.)
// End of the generated card header.
// Provisional (unread 634e4ebbe320, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrawlingFilth
    .keywords(Keywords::FEAR)
    .abilities(&[Ability::soulshift(5)])
    .card();
