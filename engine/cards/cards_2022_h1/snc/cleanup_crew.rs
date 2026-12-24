// Generated from the card store by `just card header`: notes go below the end marker.
//! Cleanup Crew {4}{G}{G}
//! Creature — Human Citizen, 6/6
//!
//! When this creature enters, choose one —
//! • Destroy target artifact.
//! • Destroy target enchantment.
//! • Exile target card from a graveyard.
//! • You gain 4 life.
// End of the generated card header.
// Provisional (unread cbac454ddf07, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CleanupCrew
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(
                &destroy(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::Types(Types::ARTIFACT),
                )],
            ),
            Mode::new(
                &destroy(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::Types(Types::ENCHANTMENT),
                )],
            ),
            Mode::new(
                &exile(target()),
                &[TargetSpec::one(TargetKind::GraveyardCard, Filter::Any)],
            ),
            Mode::new(&gain_life(you(), 4), &[]),
        ])),
    ])
    .card();
