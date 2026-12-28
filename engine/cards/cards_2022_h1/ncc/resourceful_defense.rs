// Generated from the card store by `just card header`: notes go below the end marker.
//! Resourceful Defense {2}{W}
//! Enchantment
//!
//! Whenever a permanent you control leaves the battlefield, if it had counters on it, put those
//! counters on target permanent you control.
//! {4}{W}: Move any number of counters from target permanent you control onto a second target
//! permanent you control.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LEFT: Trigger = Trigger::of(TriggerEvent::Leaves, vellum_card::Subject::A(yours()));

pub static CARD: CardDef = Printed::ResourcefulDefense
    .abilities(&[
        Ability::triggered(&LEFT)
            .only_if(&Condition::Is(Objects::TriggeredOn, with_any_counter()))
            .target(&TargetSpec::permanent(yours()))
            .effect(&put_counters_of(Objects::TriggeredOn, target())),
        Ability::activated(Cost::mana(mana("{4}{W}")))
            .targeting(&[
                TargetSpec::permanent(yours()),
                TargetSpec::permanent(yours()).distinct(),
            ])
            .effect(&move_any_number_of_counters(target(), nth_target(1))),
    ])
    .wordings(&[Wording::of(1).says_second_target()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DEFENSE: &str = Card::ResourcefulDefense;
    const BOLT: &str = Card::LightningBolt;
    const FROM: &str = Prop::Vanilla;
    const ONTO: &str = Prop::GreenCreature;

    const GROWTH: &str = Card::Battlegrowth;
    const OILED: &[Permanent] = &[Permanent::new(FROM).counters(CounterKind::Oil, 1)];

    /// P0 has the mana to put a second kind of counter on a creature and to move counters from it.
    const fn two_kinds(name: &'static str) -> Scenario {
        Scenario::new(name)
            .interaction(&[GROWTH])
            .permanents(P0, OILED)
            .hand(P0, &[GROWTH])
            .battlefield(
                P0,
                &[
                    DEFENSE,
                    ONTO,
                    Card::Forest,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
    }

    pub const SCENARIOS: &[Scenario] = &[
        two_kinds("Resourceful Defense moves the kinds of counter you choose").actions(&[
            ME.casts(GROWTH),
            ME.targets(FROM),
            Resolve,
            ME.activates(DEFENSE, 1),
            ME.targets(FROM),
            ME.targets(ONTO),
            Resolve,
            ME.removes_counter(CounterKind::PlusOne),
            ME.stops_removing(),
            ME.counters(FROM, CounterKind::PlusOne, 0),
            ME.counters(FROM, CounterKind::Oil, 1),
            ME.counters(ONTO, CounterKind::PlusOne, 1),
            ME.counters(ONTO, CounterKind::Oil, 0),
        ]),
        // "Any number" may be none.
        two_kinds("Resourceful Defense may move no counters").actions(&[
            ME.casts(GROWTH),
            ME.targets(FROM),
            Resolve,
            ME.activates(DEFENSE, 1),
            ME.targets(FROM),
            ME.targets(ONTO),
            Resolve,
            ME.stops_removing(),
            stack(0),
            ME.counters(FROM, CounterKind::PlusOne, 1),
            ME.counters(FROM, CounterKind::Oil, 1),
            ME.counters(ONTO, CounterKind::PlusOne, 0),
        ]),
        Scenario::new("Resourceful Defense puts each kind a creature died with on a land")
            .interaction(&[BOLT, GROWTH])
            .permanents(P0, OILED)
            .battlefield(P0, &[DEFENSE, Card::Mountain, Card::Forest])
            .hand(P0, &[BOLT, GROWTH])
            .actions(&[
                ME.casts(GROWTH),
                Resolve,
                ME.casts(BOLT),
                ME.targets(FROM),
                Resolve,
                ME.targets(Card::Mountain),
                Resolve,
                ME.counters(Card::Mountain, CounterKind::PlusOne, 1),
                ME.counters(Card::Mountain, CounterKind::Oil, 1),
            ]),
    ];
}
