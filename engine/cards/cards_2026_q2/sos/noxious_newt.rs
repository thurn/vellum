// Generated from the card store by `just card header`: notes go below the end marker.
//! Noxious Newt {1}{G}
//! Creature — Salamander, 1/2
//!
//! Deathtouch
//! {T}: Add {G}.
// End of the generated card header.
// Phase draft e4fd832082ae: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NoxiousNewt
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))])
    .card();
