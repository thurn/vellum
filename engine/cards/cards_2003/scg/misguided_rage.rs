// Generated from the card store by `just card header`: notes go below the end marker.
//! Misguided Rage {2}{R}
//! Sorcery
//!
//! Target player sacrifices a permanent of their choice.
// End of the generated card header.
// Provisional (unread 1bc7ea9b9526, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MisguidedRage
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sacrifice_chosen(target_player(), Filter::Any, 1))])
    .card();
