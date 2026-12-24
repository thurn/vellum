// Generated from the card store by `just card header`: notes go below the end marker.
//! Mind Sculpt {1}{U}
//! Sorcery
//!
//! Target opponent mills seven cards.
// End of the generated card header.
// Provisional (unread 70dae2f1359a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MindSculpt
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&mill(target_player(), 7))])
    .card();
