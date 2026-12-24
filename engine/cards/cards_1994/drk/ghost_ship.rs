// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghost Ship {2}{U}{U}
//! Creature — Spirit, 2/4
//!
//! Flying
//! {U}{U}{U}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread 72aac7ebaa41, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhostShip
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{U}{U}{U}"))).effect(&regenerate(this()))])
    .card();
