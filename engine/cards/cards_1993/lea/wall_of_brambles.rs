// Generated from the card store by `just card header`: notes go below the end marker.
//! Wall of Brambles {2}{G}
//! Creature — Plant Wall, 2/3
//!
//! Defender (This creature can't attack.)
//! {G}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread aa011baad144, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WallOfBrambles
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::activated(Cost::mana(mana("{G}"))).effect(&regenerate(this()))])
    .card();
