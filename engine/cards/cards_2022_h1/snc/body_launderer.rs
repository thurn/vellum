// Generated from the card store by `just card header`: notes go below the end marker.
//! Body Launderer {2}{B}{B}
//! Creature — Ogre Rogue, 3/3
//!
//! Deathtouch
//! Whenever another nontoken creature you control dies, this creature connives.
//! When this creature dies, return another target non-Rogue creature card with equal or lesser
//! power from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::BodyLaunderer
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::triggered(&Trigger::of(
            TriggerEvent::Dies,
            Subject::Another(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                nontoken(),
            ])),
        ))
        .effect(&connives(this())),
        Ability::triggered(&Trigger::DIES)
            .target(
                &TargetSpec::one(
                    TargetKind::GraveyardCard,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Not(&Filter::Subtype(Subtype::Rogue)),
                        Filter::Whose(&Players::You),
                        Filter::stat(Stat::Power, Comparison::AtMost, StatValue::SourcePower),
                    ]),
                )
                .other(),
            )
            .effect(&return_to_battlefield(target())),
    ])
    .card();
