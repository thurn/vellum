// Generated from the card store by `just card header`: notes go below the end marker.
//! Witherbloom Pledgemage {3}{B/G}{B/G}
//! Creature — Treefolk Warlock, 5/5
//!
//! Magecraft — Whenever you cast or copy an instant or sorcery spell, you gain 1 life.
// End of the generated card header.
// Provisional (unread 5b268257d4a4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WitherbloomPledgemage
    .abilities(&[Ability::triggered(
        &const { Trigger::casts_or_copies(Players::You, instant_or_sorcery()) },
    )
    .magecraft()
    .effect(&gain_life(you(), 1))])
    .card();
