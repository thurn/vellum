// Generated from the card store by `just card header`: notes go below the end marker.
//! Reroute Systems {W}
//! Instant
//!
//! Choose one —
//! • Target artifact or creature gains indestructible until end of turn. (Damage and effects that
//! say "destroy" don't destroy it.)
//! • Reroute Systems deals 2 damage to target tapped creature.
// End of the generated card header.
// Phase draft 0a29d1c195f9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RerouteSystems
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::ONE,
        repeat: false,
        extra: None,
        modes: &[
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
        ],
        spree: false,
    })])
    .card();
