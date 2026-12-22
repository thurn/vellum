// Generated from the card store by `just card header`: notes go below the end marker.
//! Igneous Inspiration {2}{R}
//! Sorcery
//!
//! Igneous Inspiration deals 3 damage to any target.
//! Learn. (You may reveal a Lesson card you own from outside the game and put it into your hand, or
//! discard a card to draw a card.)
// End of the generated card header.
// Phase draft 8c99f62938c8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IgneousInspiration
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[deal_damage_to_any_target(3), learn()]))])
    .card();
