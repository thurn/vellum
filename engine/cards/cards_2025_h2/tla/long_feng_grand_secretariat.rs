// Generated from the card store by `just card header`: notes go below the end marker.
//! Long Feng, Grand Secretariat {1}{B/G}{B/G}
//! Legendary Creature — Human Advisor, 2/3
//!
//! Whenever another creature you control or a land you control is put into a graveyard from the
//! battlefield, put a +1/+1 counter on target creature you control.
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

/// Long Feng is no "other creature", but while an effect makes it a land it is "a land you
/// control".
const CREATURE_OR_LAND_LOST: Trigger = Trigger::of(
    TriggerEvent::PutIntoGraveyard {
        from: Some(Zone::Battlefield),
    },
    Subject::A(Filter::AnyOf(&[
        Filter::All(&[
            creature(),
            Filter::Whose(&Players::You),
            Filter::Not(&Filter::OneOf(&this())),
        ]),
        Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
    ])),
);

pub static CARD: CardDef = Printed::LongFengGrandSecretariat
    .abilities(&[Ability::triggered(&CREATURE_OR_LAND_LOST)
        .target(&TargetSpec::permanent(creature_you_control()))
        .effect(&add_counters(target(), CounterKind::PlusOne, 1))])
    .card();
