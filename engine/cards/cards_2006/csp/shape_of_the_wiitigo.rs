// Generated from the card store by `just card header`: notes go below the end marker.
//! Shape of the Wiitigo {3}{G}{G}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, put six +1/+1 counters on enchanted creature.
//! At the beginning of your upkeep, put a +1/+1 counter on enchanted creature if it attacked or
//! blocked since your last upkeep. Otherwise, remove a +1/+1 counter from it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ADD: Effect = add_counters(Objects::AttachedTo, CounterKind::PlusOne, 1);
static REMOVE: Effect = Effect::Counters(CounterEffect::RemoveCounters {
    objects: Objects::AttachedTo,
    kind: Some(CounterKind::PlusOne),
    count: Amount::Fixed(1),
    up_to: false,
});
static UPKEEP: Effect = if_else(
    Condition::Is(
        Objects::AttachedTo,
        Filter::AttackedOrBlockedSinceYourLastUpkeep,
    ),
    &ADD,
    &REMOVE,
);

pub static CARD: CardDef = Printed::ShapeOfTheWiitigo
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&add_counters(Objects::AttachedTo, CounterKind::PlusOne, 6)),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&UPKEEP),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Shape of the Wiitigo adds a counter if enchanted creature attacked or blocked, else removes one")
            .hand(P0, &[Card::ShapeOfTheWiitigo])
            .library(P0, &[Card::Forest, Card::Forest, Card::Forest, Card::Forest, Card::Forest])
            .library(P1, &[Card::Island, Card::Island, Card::Island, Card::Island, Card::Island])
            .battlefield(
                P0,
                &[
                    Prop::Vanilla,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.casts(Card::ShapeOfTheWiitigo),
                ME.targets(Prop::Vanilla),
                ME.counters(Prop::Vanilla, CounterKind::PlusOne, 6),
                // Attack on turn 1, then on turn 3 upkeep it gains a +1/+1 counter (to 7).
                ME.attacks_with(Prop::Vanilla),
                THEM.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.passes(),
                THEM.answers(DecisionKind::Attacker, Pick::Done),
                advance_to(3, TurnStep::PrecombatMain),
                ME.counters(Prop::Vanilla, CounterKind::PlusOne, 7),
                // Do not attack on turn 3; block on turn 4, then on turn 5 upkeep it gains one (to 8).
                ME.passes(),
                ME.answers(DecisionKind::Attacker, Pick::Done),
                advance_to(4, TurnStep::PrecombatMain),
                THEM.passes(),
                THEM.attacks_with(Prop::Vanilla),
                ME.chooses(DecisionKind::Blocker, Prop::Vanilla),
                advance_to(5, TurnStep::PrecombatMain),
                ME.counters(Prop::Vanilla, CounterKind::PlusOne, 8),
                // Neither attack nor block before turn 7 upkeep; loses a +1/+1 counter (to 7).
                ME.passes(),
                ME.answers(DecisionKind::Attacker, Pick::Done),
                advance_to(7, TurnStep::PrecombatMain),
                ME.counters(Prop::Vanilla, CounterKind::PlusOne, 7),
            ]),
    ];
}
