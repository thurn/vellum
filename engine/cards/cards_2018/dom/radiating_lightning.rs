// Generated from the card store by `just card header`: notes go below the end marker.
//! Radiating Lightning {3}{R}
//! Instant
//!
//! Radiating Lightning deals 3 damage to target player and 1 damage to each creature that player
//! controls.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RadiatingLightning
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&Effect::Damage(DamageInstruction::DealDamageSplit {
            from: this(),
            parts: &[
                (Recipients::Players(target_player()), Amount::Fixed(3)),
                (
                    Recipients::Permanents(permanents_controlled_by(&target_player(), creature())),
                    Amount::Fixed(1),
                ),
            ],
        }))])
    .card();
