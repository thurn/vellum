// Generated from the card store by `just card header`: notes go below the end marker.
//! Ezuri, Claw of Progress {2}{G}{U}
//! Legendary Creature — Phyrexian Elf Warrior, 3/3
//!
//! Whenever a creature you control with power 2 or less enters, you get an experience counter.
//! At the beginning of combat on your turn, put X +1/+1 counters on another target creature you
//! control, where X is the number of experience counters you have.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        power_at_most(2),
    ])),
);

pub static CARD: CardDef = Printed::EzuriClawOfProgress
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&add_player_counters(
            you(),
            CounterKind::Experience,
            1,
        )),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .where_x()
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&Effect::AddCounters {
                objects: target(),
                kind: CounterKind::PlusOne,
                count: Amount::PlayerCounters(Players::You, CounterKind::Experience),
            }),
    ])
    .card();
