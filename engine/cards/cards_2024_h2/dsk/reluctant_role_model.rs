// Generated from the card store by `just card header`: notes go below the end marker.
//! Reluctant Role Model {1}{W}
//! Creature — Human Survivor, 2/2
//!
//! Survival — At the beginning of your second main phase, if this creature is tapped, put a flying,
//! lifelink, or +1/+1 counter on it.
//! Whenever this creature or another creature you control dies, if it had counters on it, put those
//! counters on up to one target creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReluctantRoleModel
    .abilities(&[
        Ability::triggered(&const { Trigger::first_step(TurnStep::PostcombatMain, Players::You) })
            .only_if(&const { Condition::Is(this(), Filter::Tapped) })
            .effect(&add_counter_of_choice(
                this(),
                &[
                    CounterKind::Flying,
                    CounterKind::Lifelink,
                    CounterKind::PlusOne,
                ],
            )),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::ThisOr(creature_you_control()),
                )
            },
        )
        .only_if(&Condition::Is(Objects::TriggeredOn, with_any_counter()))
        .target(&TargetSpec::up_to_one(TargetKind::Permanent, creature()))
        .effect(&put_counters_of(Objects::TriggeredOn, target())),
    ])
    .flavor_words(&[FlavorWord::new(0, "Survival")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
