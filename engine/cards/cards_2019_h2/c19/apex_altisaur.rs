// Generated from the card store by `just card header`: notes go below the end marker.
//! Apex Altisaur {7}{G}{G}
//! Creature — Dinosaur, 10/10
//!
//! When this creature enters, it fights up to one target creature you don't control.
//! Enrage — Whenever this creature is dealt damage, it fights up to one target creature you don't
//! control.
// End of the generated card header.
// Provisional (unread 30bbacdc5eb2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ApexAltisaur
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Whose(&Players::You)),
                ]),
            ))
            .effect(&fight(this(), target())),
        Ability::triggered(&Trigger::IS_DEALT_DAMAGE)
            .enrage()
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Whose(&Players::You)),
                ]),
            ))
            .effect(&fight(this(), target())),
    ])
    .card();
