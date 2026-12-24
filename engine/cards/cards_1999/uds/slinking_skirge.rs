// Generated from the card store by `just card header`: notes go below the end marker.
//! Slinking Skirge {3}{B}
//! Creature — Phyrexian Imp, 2/1
//!
//! Flying
//! {2}, Sacrifice this creature: Draw a card.
// End of the generated card header.
// Provisional (unread b48f0014fd7d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SlinkingSkirge
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::SACRIFICE])).effect(&draw(you(), 1)),
    ])
    .card();
