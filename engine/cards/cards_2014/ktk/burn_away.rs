// Generated from the card store by `just card header`: notes go below the end marker.
//! Burn Away {4}{R}
//! Instant
//!
//! Burn Away deals 6 damage to target creature. When that creature dies this turn, exile its
//! controller's graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BurnAway
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(6),
                },
                delay_with(1, target()),
            ])),
        Ability::triggered(&Trigger::carried_dies_this_turn()).effect(&exile(graveyard_of(
            &Players::ControllerOf(Objects::TriggeredOn),
        ))),
    ])
    .card();
