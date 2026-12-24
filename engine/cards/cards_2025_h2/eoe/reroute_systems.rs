// Generated from the card store by `just card header`: notes go below the end marker.
//! Reroute Systems {W}
//! Instant
//!
//! Choose one —
//! • Target artifact or creature gains indestructible until end of turn. (Damage and effects that
//! say "destroy" don't destroy it.)
//! • Reroute Systems deals 2 damage to target tapped creature.
// End of the generated card header.
// Provisional (unread 4449e784e79f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RerouteSystems
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &modify(
                target(),
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                ]),
            )],
        ),
        Mode::new(
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(2),
            },
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Tapped]),
            )],
        ),
    ]))])
    .card();
