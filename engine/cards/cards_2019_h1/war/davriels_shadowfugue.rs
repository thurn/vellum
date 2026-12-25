// Generated from the card store by `just card header`: notes go below the end marker.
//! Davriel's Shadowfugue {3}{B}
//! Sorcery
//!
//! Target player discards two cards and loses 2 life.
// End of the generated card header.
// Provisional (unread 053158d8f081, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DavrielsShadowfugue
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            discard(target_player(), 2),
            lose_life(target_player(), 2),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
