// Generated from the card store by `just card header`: notes go below the end marker.
//! Engulfing Eruption {2}{R}{R}
//! Sorcery
//!
//! Engulfing Eruption deals 5 damage to target creature.
// End of the generated card header.
// Provisional (unread 90d1cf50b727, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EngulfingEruption
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(5),
        })])
    .card();
