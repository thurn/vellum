// Generated from the card store by `just card header`: notes go below the end marker.
//! Giant-Sized Flying Ant {3}{U}
//! Creature — Insect, 3/2
//!
//! Flash
//! Flying
//! When this creature enters, choose one —
//! • Tap target nonland permanent.
//! • Untap target nonland permanent.
// End of the generated card header.
// Provisional (unread 6430878875fb, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GiantSizedFlyingAnt
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(
                &Effect::Tap(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::Not(&Filter::Types(Types::LAND)),
                )],
            ),
            Mode::new(
                &Effect::Untap(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::Not(&Filter::Types(Types::LAND)),
                )],
            ),
        ])),
    ])
    .card();
