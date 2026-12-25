// Generated from the card store by `just card header`: notes go below the end marker.
//! Explosive Derailment {R}
//! Instant
//!
//! Spree (Choose one or more additional costs.)
//! + {2} — Explosive Derailment deals 4 damage to target creature.
//! + {2} — Destroy target artifact.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExplosiveDerailment
    .abilities(&[Ability::modal(&Modal::spree(&[
        Mode::new(
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            },
            &[TargetSpec::creature()],
        )
        .costed(mana("{2}"), None),
        Mode::new(
            &destroy(target()),
            &[TargetSpec::permanent(Filter::Types(Types::ARTIFACT))],
        )
        .costed(mana("{2}"), None),
    ]))])
    .card();
