// Generated from the card store by `just card header`: notes go below the end marker.
//! Heat Ray {X}{R}
//! Instant
//!
//! Heat Ray deals X damage to target creature.
// End of the generated card header.
// Provisional (unread 98b467e24ede, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeatRay
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::X,
        })])
    .card();
