// Generated from the card store by `just card header`: notes go below the end marker.
//! Wall of Pine Needles {3}{G}
//! Creature — Plant Wall, 3/3
//!
//! Defender (This creature can't attack.)
//! {G}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread 3f532ae0a941, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WallOfPineNeedles
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::activated(Cost::mana(mana("{G}"))).effect(&regenerate(this()))])
    .card();
