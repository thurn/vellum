// Generated from the card store by `just card header`: notes go below the end marker.
//! Liliana's Steward {B}
//! Creature — Zombie, 1/2
//!
//! {T}, Sacrifice this creature: Target opponent discards a card. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread d46f00785742, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LilianasSteward
    .abilities(&[Ability::activated(tap_and_sacrifice())
        .as_a_sorcery()
        .target(&TargetSpec::opponent())
        .effect(&discard(target_player(), 1))])
    .card();
