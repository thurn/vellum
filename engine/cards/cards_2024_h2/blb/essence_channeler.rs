// Generated from the card store by `just card header`: notes go below the end marker.
//! Essence Channeler {1}{W}
//! Creature — Bat Cleric, 2/1
//!
//! As long as you've lost life this turn, this creature has flying and vigilance.
//! Whenever you gain life, put a +1/+1 counter on this creature.
//! When this creature dies, put its counters on target creature you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::EssenceChanneler
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::LostLifeThisTurn(Players::You)),
            modifications: &[Modification::AddKeywords(
                Keywords::FLYING.union(Keywords::VIGILANCE),
            )],
        }),
        Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
        Ability::triggered(&Trigger::of(TriggerEvent::Dies, Subject::This))
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&put_counters_of(this(), target())),
    ])
    .card();
