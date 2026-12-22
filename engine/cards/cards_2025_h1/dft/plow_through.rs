// Generated from the card store by `just card header`: notes go below the end marker.
//! Plow Through {G}
//! Sorcery
//!
//! Choose one —
//! • Target creature you control fights target creature an opponent controls. (Each deals damage
//! equal to its power to the other.)
//! • Destroy target Vehicle.
// End of the generated card header.
// Phase draft 0d1d717c1bb5: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlowThrough
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::ONE,
        repeat: false,
        extra: None,
        modes: &[
            Mode::new(
                &fight(target(), nth_target(1)),
                &[
                    TargetSpec::one(
                        TargetKind::Permanent,
                        Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                        ]),
                    ),
                    TargetSpec::one(
                        TargetKind::Permanent,
                        Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::EachOpponent),
                        ]),
                    ),
                ],
            ),
            Mode::new(
                &destroy(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::Subtype(Subtype::Vehicle),
                )],
            ),
        ],
        spree: false,
    })])
    .card();
