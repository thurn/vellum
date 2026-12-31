// Generated from the card store by `just card header`: notes go below the end marker.
//! Zabaz, the Glimmerwasp {1}
//! Legendary Artifact Creature — Insect, 0/0
//!
//! Modular 1
//! If a modular triggered ability would put one or more +1/+1 counters on a creature you control,
//! that many plus one +1/+1 counters are put on it instead.
//! {R}: Destroy target artifact you control.
//! {W}: Zabaz gains flying until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZabazTheGlimmerwasp
    .abilities(&[
        Ability::modular(1),
        Ability::modular_dies(),
        Ability::replacing(&Replacement::plus_modular_counters(
            &Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            1,
        )),
        Ability::activated(Cost::mana(mana("{R}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
            ))
            .effect(&destroy(target())),
        Ability::activated(Cost::mana(mana("{W}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ZABAZ: &str = Card::ZabazTheGlimmerwasp;
    const WORKER: &str = Card::ArcboundWorker;

    pub const SCENARIOS: &[Scenario] = &[
        // Zabaz destroys the Worker, whose modular puts its one counter on Zabaz, plus one.
        Scenario::new("Zabaz adds a counter to what modular puts on it")
            .interaction(&[WORKER])
            .battlefield(P0, &[Card::Mountain, Card::Mountain, Card::Mountain])
            .hand(P0, &[ZABAZ, WORKER])
            .actions(&[
                ME.casts(WORKER),
                Resolve,
                ME.casts(ZABAZ),
                Resolve,
                ME.counters(ZABAZ, CounterKind::PlusOne, 1),
                ME.activates(ZABAZ, 3),
                ME.targets(WORKER),
                Resolve,
                Resolve,
                ME.yes(),
                ME.counters(ZABAZ, CounterKind::PlusOne, 3),
            ]),
        Scenario::new("Zabaz adds a counter as a sacrificed Arcbound Worker moves its counters")
            .interaction(&[Card::Atog, Card::ArcboundWorker])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .permanents(
                P0,
                &[
                    Permanent::new(Card::Island),
                    Permanent::new(Card::ZabazTheGlimmerwasp).counters(CounterKind::PlusOne, 1),
                    Permanent::new(Card::Atog),
                ],
            )
            .hand(P0, &[Card::ArcboundWorker])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, Card::ArcboundWorker),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::pass(P0),
                Action::activate(P0, Card::Atog, 0),
                Action::choose(P0, DecisionKind::ChooseObject, Card::ArcboundWorker),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
                Action::pass(P0),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::ArcboundWorker),
                    count: 1,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: Card::ZabazTheGlimmerwasp,
                    token: false,
                    power: 3,
                    toughness: 3,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: Card::Atog,
                    token: false,
                    power: 3,
                    toughness: 4,
                }),
            ]),
    ];
}
