// Generated from the card store by `just card header`: notes go below the end marker.
//! Molten Rebuke {4}{R}
//! Sorcery
//!
//! Choose one or both —
//! • Molten Rebuke deals 5 damage to target creature or planeswalker.
//! • Destroy target Equipment.
// End of the generated card header.
// Phase draft cb3f90586851: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoltenRebuke
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::range(1, 2),
        repeat: false,
        extra: None,
        modes: &[
            Mode::new(
                &Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(5),
                },
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::AnyOf(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Types(Types::PLANESWALKER),
                    ]),
                )],
            ),
            Mode::new(
                &destroy(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::Subtype(Subtype::Equipment),
                )],
            ),
        ],
        spree: false,
    })])
    .card();
