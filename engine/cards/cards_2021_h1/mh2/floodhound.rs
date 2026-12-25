// Generated from the card store by `just card header`: notes go below the end marker.
//! Floodhound {U}
//! Creature — Elemental Dog, 1/2
//!
//! {3}, {T}: Investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token:
//! Draw a card.")
// End of the generated card header.
// Provisional (unread 16adfaaef60a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

pub static CARD: CardDef = Printed::Floodhound
    .abilities(
        &[Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP])).effect(&investigate())],
    )
    .card()
    .creating(&[&crate::tokens::CLUE]);
