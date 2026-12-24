// Generated from the card store by `just card header`: notes go below the end marker.
//! Archmage Emeritus {2}{U}{U}
//! Creature — Human Wizard, 2/2
//!
//! Magecraft — Whenever you cast or copy an instant or sorcery spell, draw a card.
// End of the generated card header.
// Provisional (unread b6fcf800fc20, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArchmageEmeritus
    .abilities(&[Ability::triggered(
        &const { Trigger::casts_or_copies(Players::You, instant_or_sorcery()) },
    )
    .magecraft()
    .effect(&draw(you(), 1))])
    .card();
