// Generated from the card store by `just card header`: notes go below the end marker.
//! Electrify {3}{R}
//! Instant
//!
//! Electrify deals 4 damage to target creature.
// End of the generated card header.
// Provisional (unread eeed205960bd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Electrify
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(4),
        })])
    .card();
