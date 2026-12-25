// Generated from the card store by `just card header`: notes go below the end marker.
//! Aetherstorm Roc {2}{W}{W}
//! Creature — Bird, 3/3
//!
//! Flying
//! Whenever this creature or another creature you control enters, you get {E} (an energy counter).
//! Whenever this creature attacks, you may pay {E}{E}. If you do, put a +1/+1 counter on it and tap
//! up to one target creature defending player controls.
// End of the generated card header.
// Provisional (unread 68faba359938, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::AetherstormRoc
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&add_player_counters(you(), CounterKind::Energy, 1)),
        Ability::triggered(&Trigger::ATTACKS)
            .joined(&[vellum_card::Join::Stop, vellum_card::Join::And])
            .target(
                &TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                    .that_player_controls(),
            )
            .effect(&sequence(&[
                may_pay_cost(
                    you(),
                    Cost::of(
                        ManaCost::NONE,
                        &[CostPart::PayCounters(CounterKind::Energy, 2)],
                    ),
                ),
                if_then(
                    if_you_do(),
                    &sequence(&[
                        add_counters(this(), CounterKind::PlusOne, 1),
                        Effect::Tap(target()),
                    ]),
                ),
            ])),
    ])
    .card();
