// Generated from the card store by `just card header`: notes go below the end marker.
//! Ancestral Recall {U}
//! Instant
//!
//! Target player draws three cards.
// End of the generated card header.
// Provisional (unread 8194b4a17bca, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AncestralRecall
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&draw(target_player(), 3))])
    .card();
