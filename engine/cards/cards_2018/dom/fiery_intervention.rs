// Generated from the card store by `just card header`: notes go below the end marker.
//! Fiery Intervention {4}{R}
//! Sorcery
//!
//! Choose one —
//! • Fiery Intervention deals 5 damage to target creature.
//! • Destroy target artifact.
// End of the generated card header.
// Phase draft 26998ffcbc4e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FieryIntervention
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::ONE,
        repeat: false,
        extra: None,
        modes: &[
            Mode::new(
                &Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(5),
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
        ],
        spree: false,
    })])
    .card();
