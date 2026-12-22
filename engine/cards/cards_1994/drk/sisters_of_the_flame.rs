// Generated from the card store by `just card header`: notes go below the end marker.
//! Sisters of the Flame {1}{R}{R}
//! Creature — Human Shaman, 2/2
//!
//! {T}: Add {R}.
// End of the generated card header.
// Phase draft 305451be23d6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SistersOfTheFlame
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Red))])
    .card();
