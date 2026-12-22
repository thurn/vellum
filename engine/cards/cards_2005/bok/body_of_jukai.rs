// Generated from the card store by `just card header`: notes go below the end marker.
//! Body of Jukai {7}{G}{G}
//! Creature — Spirit, 8/5
//!
//! Trample
//! Soulshift 8 (When this creature dies, you may return target Spirit card with mana value 8 or
//! less from your graveyard to your hand.)
// End of the generated card header.
// Phase draft b8b21fed19f9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BodyOfJukai
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::soulshift(8)])
    .card();
