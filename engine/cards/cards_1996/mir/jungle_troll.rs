// Generated from the card store by `just card header`: notes go below the end marker.
//! Jungle Troll {1}{R}{G}
//! Creature — Troll, 2/1
//!
//! {R}: Regenerate this creature.
//! {G}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread 557a8ab4ae41, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JungleTroll
    .abilities(&[
        Ability::activated(Cost::mana(mana("{R}"))).effect(&regenerate(this())),
        Ability::activated(Cost::mana(mana("{G}"))).effect(&regenerate(this())),
    ])
    .card();
