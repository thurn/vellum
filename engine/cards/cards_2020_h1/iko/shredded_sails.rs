// Generated from the card store by `just card header`: notes go below the end marker.
//! Shredded Sails {1}{R}
//! Instant
//!
//! Choose one —
//! • Destroy target artifact.
//! • Shredded Sails deals 4 damage to target creature with flying.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft 2d02f5507f1c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShreddedSails
    .abilities(&[
        Ability::modal(&Modal {
            tiered: false,
            choose: ModeCount::ONE,
            repeat: false,
            extra: None,
            modes: &[
                Mode::new(
                    &destroy(target()),
                    &[TargetSpec::one(
                        TargetKind::Permanent,
                        Filter::Types(Types::ARTIFACT),
                    )],
                ),
                Mode::new(
                    &Effect::DealDamage {
                        to: Recipients::Permanents(target()),
                        amount: Amount::Fixed(4),
                    },
                    &[TargetSpec::one(
                        TargetKind::Permanent,
                        Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Keywords(Keywords::FLYING),
                        ]),
                    )],
                ),
            ],
            spree: false,
        }),
        Ability::cycling(mana("{2}")),
    ])
    .card();
