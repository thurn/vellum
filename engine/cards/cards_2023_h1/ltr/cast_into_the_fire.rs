// Generated from the card store by `just card header`: notes go below the end marker.
//! Cast into the Fire {1}{R}
//! Instant
//!
//! Choose one —
//! • Cast into the Fire deals 1 damage to each of up to two target creatures.
//! • Exile target artifact.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CastIntoTheFire
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(1),
            },
            &[TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            )],
        ),
        Mode::new(
            &exile(target()),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            )],
        ),
    ]))])
    .card();
