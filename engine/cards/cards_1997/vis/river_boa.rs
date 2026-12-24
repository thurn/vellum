// Generated from the card store by `just card header`: notes go below the end marker.
//! River Boa {1}{G}
//! Creature — Snake, 2/1
//!
//! Islandwalk (This creature can't be blocked as long as defending player controls an Island.)
//! {G}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread 8eb8a09fc492, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiverBoa
    .keywords(Keywords::ISLANDWALK)
    .abilities(&[Ability::activated(Cost::mana(mana("{G}"))).effect(&regenerate(this()))])
    .card();
