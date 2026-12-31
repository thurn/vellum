// Generated from the card store by `just card header`: notes go below the end marker.
//! Promise of Tomorrow {2}{W}
//! Enchantment
//!
//! Whenever a creature you control dies, exile it.
//! At the beginning of each end step, if you control no creatures, sacrifice this enchantment and
//! return all cards exiled with it to the battlefield under your control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::PromiseOfTomorrow
    .abilities(&[
        Ability::triggered(&TRIGGER_0)
            .effect(&exile_linked(Objects::TriggeredOnIn(Zone::Graveyard))),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::Equal,
                Amount::Fixed(0),
            ))
            .effect(&sequence(&[
                sacrifice(this()),
                put_onto_battlefield(&PutOnto {
                    objects: exiled_with_this(),
                    under: Some(you()),
                    tapped: false,
                    linked: false,
                    attacking: None,
                    counters: &[],
                    changed: &[],
                    attacking_if: None,
                    counters_if: None,
                }),
            ])),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(0, Reference::It)]),
        Wording::of(1)
            .joined(&[Join::And])
            .refers(&[(1, Reference::It)]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Promise of Tomorrow exiles a dead commander and returns it when it sacrifices itself",
    )
    .interaction(&[Card::LightningBolt])
    .seed(0)
    .at(1, P0, TurnStep::Upkeep)
    .seats(4)
    .format(GameFormat::Commander)
    .life(P0, 20)
    .battlefield(
        P0,
        &[
            Card::PromiseOfTomorrow,
            Card::Mountain,
            Card::Forest,
            Card::Forest,
        ],
    )
    .hand(P0, &[Card::LightningBolt])
    .library(P0, &[Card::Island; 20])
    .command_zone(P0, &[Card::BalduvianBears])
    .life(P1, 20)
    .library(P1, &[Card::Island; 20])
    .command_zone(P1, &[Card::IsamaruHoundOfKonda])
    .life(P2, 20)
    .library(P2, &[Card::Island; 20])
    .command_zone(P2, &[Card::IsamaruHoundOfKonda])
    .life(P3, 20)
    .library(P3, &[Card::Island; 20])
    .command_zone(P3, &[Card::IsamaruHoundOfKonda])
    .actions(&[
        Action::pass(P0),
        Action::pass(P0),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::PrecombatMain,
        },
        Action::activate(P0, Card::Forest, 0),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::PrecombatMain,
        },
        Action::activate(P0, Card::Forest, 0),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::PrecombatMain,
        },
        Action::cast(P0, Card::BalduvianBears),
        Action::answer(P0, DecisionKind::PaymentPlan, Pick::Plan { i: 0 }),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::PrecombatMain,
        },
        Action::pass(P0),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::PrecombatMain,
        },
        Action::assert(Assertion::Controls {
            player: P0,
            card: Card::BalduvianBears,
            count: 1,
        }),
        Action::cast(P0, Card::LightningBolt),
        Action::choose(P0, DecisionKind::Target, Card::BalduvianBears),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::PrecombatMain,
        },
        Action::pass(P0),
        Action::answer(P0, DecisionKind::YesNo, Pick::No),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::PrecombatMain,
        },
        Action::pass(P0),
        Action::answer(P0, DecisionKind::YesNo, Pick::No),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::PrecombatMain,
        },
        Action::assert(Assertion::Count {
            player: P0,
            zone: Zone::Exile,
            card: Some(Card::BalduvianBears),
            count: 1,
        }),
        Action::assert(Assertion::Count {
            player: P1,
            zone: Zone::Exile,
            card: Some(Card::BalduvianBears),
            count: 0,
        }),
        Action::assert(Assertion::Count {
            player: P2,
            zone: Zone::Exile,
            card: Some(Card::BalduvianBears),
            count: 0,
        }),
        Action::assert(Assertion::Count {
            player: P3,
            zone: Zone::Exile,
            card: Some(Card::BalduvianBears),
            count: 0,
        }),
        Action::pass(P0),
        Action::pass(P0),
        Action::AdvanceTo {
            turn: 2,
            step: TurnStep::PrecombatMain,
        },
        Action::assert(Assertion::Controls {
            player: P0,
            card: Card::BalduvianBears,
            count: 1,
        }),
        Action::assert(Assertion::Count {
            player: P0,
            zone: Zone::Graveyard,
            card: Some(Card::PromiseOfTomorrow),
            count: 1,
        }),
        Action::pass(P1),
        Action::pass(P1),
        Action::AdvanceTo {
            turn: 2,
            step: TurnStep::End,
        },
    ])];
}
