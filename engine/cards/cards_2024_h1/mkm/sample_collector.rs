// Generated from the card store by `just card header`: notes go below the end marker.
//! Sample Collector {2}{G}
//! Creature — Troll Detective, 2/3
//!
//! Whenever this creature attacks, you may collect evidence 3. When you do, put a +1/+1 counter on
//! target creature you control. (To collect evidence 3, exile cards with total mana value 3 or
//! greater from your graveyard.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SampleCollector
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS).effect(&sequence(&[
            may_pay_cost(you(), Cost::collect_evidence(3)),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const COLLECTOR: &str = Card::SampleCollector;

    pub const SCENARIOS: &[Scenario] = &[
        // A card of mana value exactly 3 collects evidence 3 alone.
        Scenario::new("Sample Collector collects evidence with a card of mana value 3")
            .battlefield(P0, &[COLLECTOR])
            .graveyard(P0, &[Prop::Flier])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(COLLECTOR),
                ME.picks_up_to(Prop::Flier),
                ME.has(Zone::Exile, Prop::Flier, 1),
                ME.counters(COLLECTOR, CounterKind::PlusOne, 1),
            ]),
        // The counter goes on the creature chosen as the target, which need not be Sample
        // Collector.
        Scenario::new("Sample Collector puts the counter on another creature")
            .battlefield(P0, &[COLLECTOR, Prop::Vanilla])
            .graveyard(P0, &[Prop::Flier])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(COLLECTOR),
                ME.done_attacking(),
                ME.picks_up_to(Prop::Flier),
                ME.targets(Prop::Vanilla),
                ME.counters(Prop::Vanilla, CounterKind::PlusOne, 1),
                ME.counters(COLLECTOR, CounterKind::PlusOne, 0),
            ]),
        // The end of the first pick declines: nothing is exiled, and "when you do" doesn't
        // trigger.
        Scenario::new("Sample Collector's controller declines to collect evidence")
            .battlefield(P0, &[COLLECTOR])
            .graveyard(P0, &[Prop::Flier])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(COLLECTOR),
                ME.done_picking(),
                ME.has(Zone::Graveyard, Prop::Flier, 1),
                ME.counters(COLLECTOR, CounterKind::PlusOne, 0),
            ]),
        // A graveyard short of 3 can't collect evidence (see CR 701.59b), so nothing is asked.
        Scenario::new("Sample Collector with a graveyard short of 3 collects no evidence")
            .battlefield(P0, &[COLLECTOR])
            .graveyard(P0, &[Prop::Vanilla])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(COLLECTOR),
                advance_to(1, TurnStep::EndOfCombat),
                ME.has(Zone::Graveyard, Prop::Vanilla, 1),
                ME.counters(COLLECTOR, CounterKind::PlusOne, 0),
            ]),
    ];
}
