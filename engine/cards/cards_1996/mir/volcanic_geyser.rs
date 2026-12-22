// Generated from the card store by `just card header`: notes go below the end marker.
//! Volcanic Geyser {X}{R}{R}
//! Instant
//!
//! Volcanic Geyser deals X damage to any target.
// End of the generated card header.
// Phase draft 0a8893f4ce62: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::VolcanicGeyser
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::X,
        })])
    .card();
