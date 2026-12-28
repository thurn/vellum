// Generated from the card store by `just card header`: notes go below the end marker.
//! Stalking Vengeance {5}{R}{R}
//! Creature — Avatar, 5/5
//!
//! Haste
//! Whenever another creature you control dies, it deals damage equal to its power to target player
//! or planeswalker.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StalkingVengeance
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    TriggerEvent::Dies,
                    vellum_card::Subject::Another(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ])),
                )
            },
        )
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&damage_from(
            Objects::TriggeredOn,
            &Recipients::target(vellum_card::SpecIx::new(0)),
            Amount::Power(Objects::TriggeredOn),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
