// Generated from the card store by `just card header`: notes go below the end marker.
//! Vine Trellis {1}{G}
//! Creature — Plant Wall, 0/4
//!
//! Defender (This creature can't attack.)
//! {T}: Add {G}.
// End of the generated card header.
// Phase draft 9b6ee47fd196: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VineTrellis
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))])
    .card();
