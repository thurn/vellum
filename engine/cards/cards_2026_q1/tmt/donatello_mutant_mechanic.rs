// Generated from the card store by `just card header`: notes go below the end marker.
//! Donatello, Mutant Mechanic {3}{U}
//! Legendary Creature — Mutant Ninja Turtle, 3/5
//!
//! {T}: Put three +1/+1 counters on target artifact you control. If it isn't a creature, it becomes
//! a 0/0 Robot creature in addition to its other types. Activate only as a sorcery.
//! Whenever an artifact you control is put into a graveyard from the battlefield, if it had
//! counters on it, put those counters on up to one target artifact or creature you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

/// "An artifact you control is put into a graveyard from the battlefield", which is to die
/// ([CR 700.4](https://yawgatog.com/resources/magic-rules/#R7004)). The death looks back at the
/// artifact as it last existed, counters and all.
const ARTIFACT_LOST: Trigger = Trigger::of(
    TriggerEvent::Dies,
    Subject::A(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::DonatelloMutantMechanic
    .abilities(&[
        Ability::activated(Cost::TAP)
            .as_a_sorcery()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 3),
                if_then(
                    Condition::Not(&Condition::Is(target(), Filter::Types(Types::CREATURE))),
                    &modify(
                        target(),
                        &[
                            Modification::SetBasePt(&Amount::Fixed(0), &Amount::Fixed(0)),
                            Modification::AddTypes(Types::CREATURE),
                            Modification::AddSubtype(Subtype::Robot),
                        ],
                        Duration::Indefinite,
                    ),
                ),
            ])),
        Ability::triggered(&ARTIFACT_LOST)
            .only_if(&Condition::Is(Objects::TriggeredOn, with_any_counter()))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT.union(Types::CREATURE)),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&put_counters_of(Objects::TriggeredOn, target())),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DON: &str = Card::DonatelloMutantMechanic;
    const PLATE: &str = Card::CommandersPlate;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("an artifact that is no creature becomes a 0/0 Robot with three counters")
            .interaction(&[Card::CommandersPlate])
            .battlefield(P0, &[DON, PLATE])
            .actions(&[
                ME.activates(DON, 0),
                Resolve,
                ME.creature(PLATE, true),
                ME.has_subtype(PLATE, Subtype::Robot, true),
                ME.pt(PLATE, 3, 3),
            ]),
        Scenario::new("the counters of a destroyed artifact move to Donatello")
            .interaction(&[Card::CommandersPlate, Card::LightningBolt])
            .battlefield(P0, &[DON, PLATE, Card::Mountain])
            .hand(P0, &[Card::LightningBolt])
            .actions(&[
                ME.activates(DON, 0),
                Resolve,
                ME.casts(Card::LightningBolt),
                ME.targets(PLATE),
                ME.target_count(1),
                Resolve,
                ME.counters(DON, CounterKind::PlusOne, 3),
            ]),
        Scenario::new("Donatello's counters leave Ornithopter's own power and toughness")
            .interaction(&[])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[Card::DonatelloMutantMechanic, "Ornithopter"])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::activate(P0, Card::DonatelloMutantMechanic, 0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::PermanentState {
                    object: SnapshotRef {
                        zone: Zone::Battlefield,
                        player: P0,
                        name: Some("Ornithopter"),
                        index: 0,
                    },
                    state: vellum_scenario_types::PermanentState {
                        colors: vellum_card::Colors(0),
                        types: vellum_card::Types(5),
                        subtypes: vellum_card::Subtypes([
                            0,
                            0,
                            0,
                            0,
                            0,
                            0,
                            0,
                            281_474_976_710_656,
                            0,
                        ]),
                        all_creature_types: false,
                        keywords: vellum_card::Keywords(256),
                        damage: 0,
                        attached_to: None,
                        enchanted_player: None,
                        pt: Some((3, 5)),
                    },
                }),
                Action::assert(Assertion::Creature {
                    player: P0,
                    card: "Ornithopter",
                    creature: true,
                }),
                Action::assert(Assertion::Subtype {
                    player: P0,
                    card: "Ornithopter",
                    subtype: vellum_card::Subtype::Thopter,
                    has: true,
                }),
                Action::assert(Assertion::Subtype {
                    player: P0,
                    card: "Ornithopter",
                    subtype: vellum_card::Subtype::Robot,
                    has: false,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: "Ornithopter",
                    token: false,
                    power: 3,
                    toughness: 5,
                }),
            ]),
        Scenario::new("Donatello turns Sol Ring into a 3/3 Robot creature")
            .interaction(&[Card::SolRing])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &[Card::DonatelloMutantMechanic, Card::SolRing])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PrecombatMain,
                },
                Action::activate(P0, Card::DonatelloMutantMechanic, 0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::PermanentState {
                    object: SnapshotRef {
                        zone: Zone::Battlefield,
                        player: P0,
                        name: Some(Card::SolRing),
                        index: 0,
                    },
                    state: vellum_scenario_types::PermanentState {
                        colors: vellum_card::Colors(0),
                        types: vellum_card::Types(5),
                        subtypes: vellum_card::Subtypes([
                            0,
                            0,
                            0,
                            0,
                            0,
                            0,
                            140_737_488_355_328,
                            0,
                            0,
                        ]),
                        all_creature_types: false,
                        keywords: vellum_card::Keywords(0),
                        damage: 0,
                        attached_to: None,
                        enchanted_player: None,
                        pt: Some((3, 3)),
                    },
                }),
                Action::assert(Assertion::Creature {
                    player: P0,
                    card: Card::SolRing,
                    creature: true,
                }),
                Action::assert(Assertion::Subtype {
                    player: P0,
                    card: Card::SolRing,
                    subtype: vellum_card::Subtype::Robot,
                    has: true,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: Card::SolRing,
                    token: false,
                    power: 3,
                    toughness: 3,
                }),
            ]),
    ];
}
