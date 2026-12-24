// Generated from the card store by `just card header`: notes go below the end marker.
//! Miriam, Herd Whisperer {G}{W}
//! Legendary Creature — Human Druid, 3/2
//!
//! During your turn, Mounts and Vehicles you control have hexproof.
//! Whenever a Mount or Vehicle you control attacks, put a +1/+1 counter on it.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const MOUNT_OR_VEHICLE: Filter = Filter::AnyOf(&[
    Filter::Subtype(Subtype::Mount),
    Filter::Subtype(Subtype::Vehicle),
]);

const ATTACKS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        MOUNT_OR_VEHICLE,
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::MiriamHerdWhisperer
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[MOUNT_OR_VEHICLE, yours()])),
            condition: Some(Condition::TurnOf(Players::You)),
            modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
        }),
        Ability::triggered(&ATTACKS).effect(&add_counters(
            Objects::TriggeredOn,
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
