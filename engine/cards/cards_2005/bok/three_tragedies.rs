// Generated from the card store by `just card header`: notes go below the end marker.
//! Three Tragedies {3}{B}{B}
//! Sorcery — Arcane
//!
//! Target player discards three cards.
// End of the generated card header.
// Provisional (unread e52276f6b3d3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThreeTragedies
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&discard(target_player(), 3))])
    .card();
