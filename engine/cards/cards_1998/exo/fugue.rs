// Generated from the card store by `just card header`: notes go below the end marker.
//! Fugue {3}{B}{B}
//! Sorcery
//!
//! Target player discards three cards.
// End of the generated card header.
// Provisional (unread cfce01defe1b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Fugue
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&discard(target_player(), 3))])
    .card();
