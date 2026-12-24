// Generated from the card store by `just card header`: notes go below the end marker.
//! Gilt-Leaf Seer {2}{G}
//! Creature — Elf Shaman, 2/2
//!
//! {G}, {T}: Look at the top two cards of your library, then put them back in any order.
// End of the generated card header.
// Provisional (unread a05878349cdf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GiltLeafSeer
    .abilities(
        &[Ability::activated(Cost::of(mana("{G}"), &[CostPart::TAP]))
            .joined(&[vellum_card::Join::Then])
            .effect(&reorder_top(you(), 2))],
    )
    .card();
