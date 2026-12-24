// Generated from the card store by `just card header`: notes go below the end marker.
//! Rune-Sealed Wall {2}{U}
//! Artifact Creature — Wall, 0/6
//!
//! Defender
//! {T}: Surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
// End of the generated card header.
// Provisional (unread 19dd5ebe6522, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RuneSealedWall
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::activated(Cost::TAP).effect(&surveil(you(), 1))])
    .card();
