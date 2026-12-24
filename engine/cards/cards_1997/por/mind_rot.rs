// Generated from the card store by `just card header`: notes go below the end marker.
//! Mind Rot {2}{B}
//! Sorcery
//!
//! Target player discards two cards.
// End of the generated card header.
// Provisional (unread d3830e237cb9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MindRot
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&discard(target_player(), 2))])
    .card();
