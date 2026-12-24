// Generated from the card store by `just card header`: notes go below the end marker.
//! Uthden Troll {2}{R}
//! Creature — Troll, 2/2
//!
//! {R}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread d78bcc46d1b7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UthdenTroll
    .abilities(&[Ability::activated(Cost::mana(mana("{R}"))).effect(&regenerate(this()))])
    .card();
