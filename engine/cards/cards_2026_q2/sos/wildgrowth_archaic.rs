// Generated from the card store by `just card header`: notes go below the end marker.
//! Wildgrowth Archaic {2/G}{2/G}
//! Creature — Avatar, 0/0
//!
//! Reach, trample
//! Converge — This creature enters with a +1/+1 counter on it for each color of mana spent to cast
//! it.
//! Whenever you cast a creature spell, that creature enters with X additional +1/+1 counters on it,
//! where X is the number of colors of mana spent to cast it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WildgrowthArchaic
    .keywords(Keywords::REACH.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Paid(PaidAmount::ColorsSpent),
        )),
        Ability::triggered(&Trigger::casts(Players::You, creature()))
            .where_x()
            .effect(&enters_with_additional(
                Objects::TriggeredOn,
                CounterKind::PlusOne,
                Amount::Paid(PaidAmount::ColorsSpentOf(Objects::TriggeredOn)),
            )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .flavor_words(&[FlavorWord::new(0, "Converge")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ARCHAIC: Permanent =
        Permanent::new(Card::WildgrowthArchaic).counters(CounterKind::PlusOne, 2);

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Two Archaics each add a counter for each color spent")
            .permanents(P0, &[ARCHAIC, ARCHAIC])
            .battlefield(P0, &[Card::Forest, Card::Island])
            .hand(P0, &[Prop::GreenCreature])
            .actions(&[
                ME.casts(Prop::GreenCreature),
                Resolve,
                Resolve,
                Resolve,
                ME.counters(Prop::GreenCreature, CounterKind::PlusOne, 4),
            ]),
        Scenario::new("Two mana of one color count once")
            .permanents(P0, &[ARCHAIC])
            .battlefield(P0, &[Card::Forest; 2])
            .hand(P0, &[Prop::GreenCreature])
            .actions(&[
                ME.casts(Prop::GreenCreature),
                Resolve,
                Resolve,
                ME.counters(Prop::GreenCreature, CounterKind::PlusOne, 1),
            ]),
        Scenario::new("A countered creature leaves nothing for the next one")
            .permanents(P0, &[ARCHAIC])
            .battlefield(
                P0,
                &[Card::Forest, Card::Island, Card::Island, Card::Island],
            )
            .hand(P0, &[Prop::GreenCreature, Prop::Vanilla])
            .battlefield(P1, &[Card::Island; 2])
            .hand(P1, &[Prop::Instant])
            .actions(&[
                ME.casts(Prop::GreenCreature),
                THEM.casts(Prop::Instant),
                Resolve,
                ME.has(Zone::Graveyard, Prop::GreenCreature, 1),
                ME.casts(Prop::Vanilla),
                Resolve,
                Resolve,
                ME.counters(Prop::Vanilla, CounterKind::PlusOne, 1),
            ]),
        Scenario::new("A blinked creature returns without the additional counters")
            .interaction(&[Card::Cloudshift])
            .permanents(P0, &[ARCHAIC])
            .battlefield(P0, &[Card::Forest, Card::Forest, Card::Plains])
            .hand(P0, &[Prop::GreenCreature, Card::Cloudshift])
            .actions(&[
                ME.casts(Prop::GreenCreature),
                ME.answers(DecisionKind::PaymentPlan, Pick::Plan { i: 1 }),
                Resolve,
                Resolve,
                ME.counters(Prop::GreenCreature, CounterKind::PlusOne, 1),
                ME.casts(Card::Cloudshift),
                ME.targets(Prop::GreenCreature),
                Resolve,
                ME.counters(Prop::GreenCreature, CounterKind::PlusOne, 0),
            ]),
        Scenario::new("Runadi's counters and the Archaic's add together")
            .interaction(&[Card::RunadiBehemothCaller, Card::CrawWurm])
            .permanents(P0, &[ARCHAIC])
            .battlefield(
                P0,
                &[
                    Card::RunadiBehemothCaller,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Island,
                ],
            )
            .hand(P0, &[Card::CrawWurm])
            .actions(&[
                ME.casts(Card::CrawWurm),
                ME.answers(DecisionKind::PaymentPlan, Pick::Plan { i: 0 }),
                Action::order_trigger(P0, Card::WildgrowthArchaic, 1),
                Resolve,
                Resolve,
                Resolve,
                ME.counters(Card::CrawWurm, CounterKind::PlusOne, 4),
            ]),
    ];
}
