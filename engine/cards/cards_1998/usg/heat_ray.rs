// Generated from the card store by `just card header`: notes go below the end marker.
//! Heat Ray {X}{R}
//! Instant
//!
//! Heat Ray deals X damage to target creature.
// End of the generated card header.
// Phase draft 98b467e24ede: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeatRay
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::X,
        })])
    .card();
