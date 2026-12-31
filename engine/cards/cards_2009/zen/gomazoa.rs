// Generated from the card store by `just card header`: notes go below the end marker.
//! Gomazoa {2}{U}
//! Creature — Jellyfish, 0/3
//!
//! Defender, flying
//! {T}: Put this creature and each creature it's blocking on top of their owners' libraries, then
//! those players shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THIS_AND_BLOCKING: Objects = Objects::And(
    &this(),
    &permanents(Filter::All(&[
        creature(),
        Filter::InCombatWith(CombatSide::BlockedBy, &this()),
    ])),
);

pub static CARD: CardDef = Printed::Gomazoa
    .keywords(Keywords::DEFENDER.union(Keywords::FLYING))
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::TAP])).effect(&sequence(&[
            put_into_library(THIS_AND_BLOCKING, LibraryPosition::Top),
            shuffle(Players::OwnerOf(those())),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Gomazoa removed from combat no longer takes the attacker with it")
            .interaction(&[Card::LabyrinthOfSkophos])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    "Fortress Crab",
                    Card::LabyrinthOfSkophos,
                    Card::Wastes,
                    Card::Wastes,
                    Card::Wastes,
                    Card::Wastes,
                ],
            )
            .library(P0, &[Card::Island; 20])
            .battlefield(P1, &[Card::Gomazoa])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::choose(P0, DecisionKind::Attacker, "Fortress Crab"),
                Action::pass(P0),
                Action::pass(P1),
                Action::choose(P1, DecisionKind::Blocker, Card::Gomazoa),
                Action::activate(P0, Card::LabyrinthOfSkophos, 1),
                Action::choose(P0, DecisionKind::Target, Card::Gomazoa),
                Action::pass(P1),
                Action::activate(P1, Card::Gomazoa, 0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Library,
                    card: Some(Card::Gomazoa),
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Fortress Crab",
                    count: 1,
                }),
            ]),
        Scenario::new("Gomazoa sacrificed in response still shuffles the attacker away")
            .interaction(&[Card::BloodBairn])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &["Fortress Crab"])
            .library(P0, &[Card::Island; 20])
            .battlefield(P1, &[Card::Gomazoa, Card::BloodBairn])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::choose(P0, DecisionKind::Attacker, "Fortress Crab"),
                Action::pass(P1),
                Action::choose(P1, DecisionKind::Blocker, Card::Gomazoa),
                Action::answer(P1, DecisionKind::Blocker, Pick::Done),
                Action::activate(P1, Card::Gomazoa, 0),
                Action::activate(P1, Card::BloodBairn, 0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some(Card::Gomazoa),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Library,
                    card: Some("Fortress Crab"),
                    count: 1,
                }),
            ]),
        Scenario::new("Gomazoa put in by Aetherplasm shuffles away the attacker")
            .interaction(&[Card::Aetherplasm, Card::Fervor])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &["Fortress Crab"])
            .library(P0, &[Card::Island; 20])
            .battlefield(P1, &[Card::Aetherplasm, Card::Fervor])
            .hand(P1, &[Card::Gomazoa])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::choose(P0, DecisionKind::Attacker, "Fortress Crab"),
                Action::choose(P1, DecisionKind::Blocker, Card::Aetherplasm),
                Action::answer(P1, DecisionKind::YesNo, Pick::Yes),
                Action::choose(P1, DecisionKind::ChooseUpTo, Card::Gomazoa),
                Action::activate(P1, Card::Gomazoa, 0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Library,
                    card: Some(Card::Gomazoa),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Library,
                    card: Some("Fortress Crab"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Hand,
                    card: Some(Card::Aetherplasm),
                    count: 1,
                }),
            ]),
    ];
}
