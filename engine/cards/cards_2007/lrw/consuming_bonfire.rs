// Generated from the card store by `just card header`: notes go below the end marker.
//! Consuming Bonfire {3}{R}{R}
//! Kindred Sorcery — Elemental
//!
//! Choose one —
//! • Consuming Bonfire deals 4 damage to target non-Elemental creature.
//! • Consuming Bonfire deals 7 damage to target Treefolk creature.
// End of the generated card header.
// Phase draft 6254a28087bf: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConsumingBonfire
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::ONE,
        repeat: false,
        extra: None,
        modes: &[
            Mode::new(
                &Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(4),
                },
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Not(&Filter::Subtype(Subtype::Elemental)),
                    ]),
                )],
            ),
            Mode::new(
                &Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(7),
                },
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Subtype(Subtype::Treefolk),
                    ]),
                )],
            ),
        ],
        spree: false,
    })])
    .card();
