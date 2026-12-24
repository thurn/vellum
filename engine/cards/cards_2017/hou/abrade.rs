// Generated from the card store by `just card header`: notes go below the end marker.
//! Abrade {1}{R}
//! Instant
//!
//! Choose one —
//! • Abrade deals 3 damage to target creature.
//! • Destroy target artifact.
// End of the generated card header.
// Provisional (unread cb0cafd1acb2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Abrade
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(3),
            },
            &[TargetSpec::creature()],
        ),
        Mode::new(
            &destroy(target()),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            )],
        ),
    ]))])
    .card();
