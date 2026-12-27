// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul's Grace {1}{W}
//! Instant
//!
//! You gain life equal to target creature's power.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulsGrace
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Power(target()),
        })])
    .card();
