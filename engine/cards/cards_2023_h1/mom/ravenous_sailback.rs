// Generated from the card store by `just card header`: notes go below the end marker.
//! Ravenous Sailback {4}{G}
//! Creature — Dinosaur, 3/4
//!
//! When this creature enters, choose one —
//! • This creature gains haste until end of turn.
//! • Destroy target artifact or enchantment.
// End of the generated card header.
// Provisional (unread 3b7bfc2a87c8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RavenousSailback
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(
                &modify(
                    this(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::EndOfTurn,
                ),
                &[],
            ),
            Mode::new(
                &destroy(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::AnyOf(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Types(Types::ENCHANTMENT),
                    ]),
                )],
            ),
        ])),
    ])
    .card();
