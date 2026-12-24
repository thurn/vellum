// Generated from the card store by `just card header`: notes go below the end marker.
//! Repulsor Rays {R}
//! Sorcery
//!
//! Repulsor Rays deals 3 damage to target creature.
// End of the generated card header.
// Provisional (unread beed22412682, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RepulsorRays
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(3),
        })])
    .card();
