// Generated from the card store by `just card header`: notes go below the end marker.
//! Archive Arbiter {6}
//! Artifact Creature — Sphinx, 4/4
//!
//! Flying
//! When this creature enters, choose one —
//! • Destroy target noncreature, nonland permanent.
//! • You gain 4 life.
// End of the generated card header.
// Provisional (unread a3eae2e7e810, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArchiveArbiter
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(
                &destroy(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Not(&Filter::Types(Types::CREATURE)),
                        Filter::Not(&Filter::Types(Types::LAND)),
                    ]),
                )],
            ),
            Mode::new(&gain_life(you(), 4), &[]),
        ])),
    ])
    .card();
