// Generated from the card store by `just card header`: notes go below the end marker.
//! Stream of Life {X}{G}
//! Sorcery
//!
//! Target player gains X life.
// End of the generated card header.
// Provisional (unread 240970755f0e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StreamOfLife
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&Effect::GainLife {
            player: target_player(),
            amount: Amount::X,
        })])
    .card();
