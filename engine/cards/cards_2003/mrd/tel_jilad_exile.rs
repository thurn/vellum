// Generated from the card store by `just card header`: notes go below the end marker.
//! Tel-Jilad Exile {3}{G}
//! Creature — Troll Warrior, 2/3
//!
//! {1}{G}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread 3ca08b6d88d6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TelJiladExile
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{G}"))).effect(&regenerate(this()))])
    .card();
