// Generated from the card store by `just card header`: notes go below the end marker.
//! Weight of Spires {R}
//! Instant
//!
//! Weight of Spires deals damage to target creature equal to the number of nonbasic lands that
//! creature's controller controls.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WeightOfSpires
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Count(&permanents_controlled_by(
                &controller_of(target()),
                nonbasic_land(),
            )),
        })])
    .card();
