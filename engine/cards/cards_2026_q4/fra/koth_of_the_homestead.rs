// Generated from the card store by `just card header`: notes go below the end marker.
//! Koth of the Homestead {2}{W}
//! Legendary Creature — Human Citizen, 2/3
//!
//! Landfall — Whenever a land you control enters, you gain 1 life.
//! Whenever a Plains you control enters, put a +1/+1 counter on target creature.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);
const TRIGGER_1: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Plains),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::KothOfTheHomestead
    .abilities(&[
        Ability::triggered(&TRIGGER_0)
            .landfall()
            .effect(&gain_life(you(), 1)),
        Ability::triggered(&TRIGGER_1)
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("A Plains entering gains 1 life and puts a counter on the target")
                .hand(P0, &[Card::Plains])
                .battlefield(P0, &[Card::KothOfTheHomestead, Prop::Vanilla])
                .actions(&[
                    ME.plays(Card::Plains),
                    Action::order_trigger(P0, Card::KothOfTheHomestead, 0),
                    ME.targets(Prop::Vanilla),
                    Resolve,
                    Resolve,
                    ME.life(21),
                    ME.counters(Prop::Vanilla, CounterKind::PlusOne, 1),
                ]),
        ];
}
