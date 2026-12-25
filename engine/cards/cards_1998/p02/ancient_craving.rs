// Generated from the card store by `just card header`: notes go below the end marker.
//! Ancient Craving {3}{B}
//! Sorcery
//!
//! You draw three cards and you lose 3 life.
// End of the generated card header.
// Provisional (unread 36b4ee8b4be8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AncientCraving
    .abilities(&[Ability::spell()
        .says_you()
        .joined(&[vellum_card::Join::And])
        .effect(&sequence(&[draw(you(), 3), lose_life(you(), 3)]))])
    .card();
