// Generated from the card store by `just card header`: notes go below the end marker.
//! Suffocating Blast {1}{U}{U}{R}
//! Instant
//!
//! Counter target spell and Suffocating Blast deals 3 damage to target creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SuffocatingBlast
    .abilities(&[Ability::spell()
        .targeting(&[TargetSpec::spell(), TargetSpec::creature()])
        .effect(&sequence(&[
            counter(target()),
            Effect::DealDamage {
                to: Recipients::Permanents(nth_target(1)),
                amount: Amount::Fixed(3),
            },
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
