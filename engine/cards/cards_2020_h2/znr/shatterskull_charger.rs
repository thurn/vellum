// Generated from the card store by `just card header`: notes go below the end marker.
//! Shatterskull Charger {1}{R}{R}
//! Creature — Giant Warrior, 4/3
//!
//! Kicker {2}
//! Trample, haste
//! If this creature was kicked, it enters with a +1/+1 counter on it.
//! At the beginning of your end step, if this creature doesn't have a +1/+1 counter on it, return
//! it to its owner's hand.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShatterskullCharger
    .keywords(Keywords::HASTE.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(1),
        ))
        .only_if(&Condition::Paid(CastingKind::Kicker)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Not(&Condition::Is(
                Objects::This,
                Filter::WithCounter(Some(CounterKind::PlusOne)),
            )))
            .effect(&return_to_hand(this())),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It), (2, Reference::It)])])
    .casting(&[CastingOption::Kicker {
        cost: mana("{2}"),
        min_x: 0,
        parts: &[],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CHARGER: &str = Card::ShatterskullCharger;
    const BATTLEGROWTH: &str = Card::Battlegrowth;
    const ACT: &str = Card::HeartlessAct;

    const KICKED: Action = Action::Cast {
        player: P0,
        card: CHARGER,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };

    const fn charging(name: &'static str) -> Scenario {
        Scenario::new(name).hand(P0, &[CHARGER]).battlefield(
            P0,
            &[
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Swamp,
                Card::Swamp,
                Card::Forest,
            ],
        )
    }

    pub const SCENARIOS: &[Scenario] = &[
        charging("A kicked Charger keeps its counter and stays").actions(&[
            KICKED,
            Resolve,
            ME.counters(CHARGER, CounterKind::PlusOne, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(1, TurnStep::End),
            stack(0),
            ME.controls(CHARGER, 1),
        ]),
        charging("An unkicked Charger returns at the end step").actions(&[
            ME.casts(CHARGER),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.has(Zone::Hand, CHARGER, 1),
        ]),
        charging("A kicked Charger whose counter was removed returns at the end step")
            .interaction(&[ACT])
            .hand(P0, &[CHARGER, ACT])
            .actions(&[
                KICKED,
                Resolve,
                ME.casts(ACT),
                Resolve,
                ME.removes_counter(CounterKind::PlusOne),
                ME.counters(CHARGER, CounterKind::PlusOne, 0),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.has(Zone::Hand, CHARGER, 1),
            ]),
        charging("A counter added in response keeps the Charger on the battlefield")
            .interaction(&[BATTLEGROWTH])
            .hand(P0, &[CHARGER, BATTLEGROWTH])
            .actions(&[
                ME.casts(CHARGER),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(1, TurnStep::End),
                ME.casts(BATTLEGROWTH),
                Resolve,
                Resolve,
                ME.controls(CHARGER, 1),
                ME.counters(CHARGER, CounterKind::PlusOne, 1),
            ]),
    ];
}
