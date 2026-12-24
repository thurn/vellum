// Generated from the card store by `just card header`: notes go below the end marker.
//! Yavimaya Gnats {2}{G}
//! Creature — Insect, 0/1
//!
//! Flying
//! {G}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread 7dfc8265e70a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YavimayaGnats
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{G}"))).effect(&regenerate(this()))])
    .card();
