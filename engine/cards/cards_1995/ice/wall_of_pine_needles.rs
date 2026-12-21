// Generated from the card store by `just card header`: notes go below the end marker.
//! Wall of Pine Needles {3}{G}
//! Creature — Plant Wall, 3/3
//!
//! Defender (This creature can't attack.)
//! {G}: Regenerate this creature.
// End of the generated card header.
// Phase draft 3f532ae0a941: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WallOfPineNeedles
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::activated(Cost::mana(mana("{G}"))).effect(&regenerate(this()))])
    .card();
