// Generated from the card store by `just card header`: notes go below the end marker.
//! Igneous Inspiration {2}{R}
//! Sorcery
//!
//! Igneous Inspiration deals 3 damage to any target.
//! Learn. (You may reveal a Lesson card you own from outside the game and put it into your hand, or
//! discard a card to draw a card.)
// End of the generated card header.
// Provisional (unread 8c99f62938c8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IgneousInspiration
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[deal_damage_to_any_target(3), learn()]))])
    .card();
