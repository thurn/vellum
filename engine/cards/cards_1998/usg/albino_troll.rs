// Generated from the card store by `just card header`: notes go below the end marker.
//! Albino Troll {1}{G}
//! Creature — Troll, 3/3
//!
//! Echo {1}{G} (At the beginning of your upkeep, if this came under your control since the
//! beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
//! {1}{G}: Regenerate this creature.
// End of the generated card header.
// Provisional (unread 8fe33c295aaa, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlbinoTroll
    .abilities(&[
        Ability::echo(mana("{1}{G}")),
        Ability::activated(Cost::mana(mana("{1}{G}"))).effect(&regenerate(this())),
    ])
    .card();
