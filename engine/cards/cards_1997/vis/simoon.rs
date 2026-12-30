// Generated from the card store by `just card header`: notes go below the end marker.
//! Simoon {R}{G}
//! Instant
//!
//! Simoon deals 1 damage to each creature target opponent controls.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Simoon
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(permanents_controlled_by(
                &target_player(),
                Filter::Types(Types::CREATURE),
            )),
            amount: Amount::Fixed(1),
        })])
    .card();
