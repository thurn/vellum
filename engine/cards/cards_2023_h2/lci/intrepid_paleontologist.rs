// Generated from the card store by `just card header`: notes go below the end marker.
//! Intrepid Paleontologist {1}{G}
//! Creature — Human Druid, 2/2
//!
//! {T}: Add one mana of any color.
//! {2}: Exile target card from a graveyard.
//! You may cast Dinosaur creature spells from among cards you own exiled with this creature. If you
//! cast a spell this way, that creature enters with a finality counter on it. (If a creature with a
//! finality counter on it would die, exile it instead.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CAST_DINOSAURS: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::CastOwnedExiledWithThis {
        spells: Filter::All(&[creature(), Filter::Subtype(Subtype::Dinosaur)]),
        enters_with: Some((CounterKind::Finality, 1)),
    },
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::IntrepidPaleontologist
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::activated(Cost::mana(mana("{2}")))
            .target(&TargetSpec::graveyard_card(Filter::Any))
            .effect(&exile_linked(target())),
        Ability::rule_change(&CAST_DINOSAURS),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "Intrepid Paleontologist casts an exiled Dinosaur you own, with a finality counter",
        )
        .interaction(&[Card::ScytheclawRaptor])
        .seed(0)
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                Card::IntrepidPaleontologist,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
            ],
        )
        .graveyard(P0, &["Frenzied Raptor"])
        .library(P0, &[Card::Island; 20])
        .graveyard(P1, &[Card::ScytheclawRaptor])
        .library(P1, &[Card::Island; 20])
        .actions(&[
            Action::activate(P0, Card::IntrepidPaleontologist, 1),
            Action::choose(P0, DecisionKind::Target, "Frenzied Raptor"),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PrecombatMain,
            },
            Action::activate(P0, Card::IntrepidPaleontologist, 1),
            Action::choose(P0, DecisionKind::Target, Card::ScytheclawRaptor),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PrecombatMain,
            },
            Action::pass(P0),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PrecombatMain,
            },
            Action::pass(P0),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::PrecombatMain,
            },
            Action::assert(Assertion::CastAvailable {
                player: P0,
                zone: Zone::Exile,
                card: "Frenzied Raptor",
                available: true,
            }),
            Action::cast(P0, "Frenzied Raptor"),
            Action::AdvanceTo {
                turn: 1,
                step: TurnStep::BeginningOfCombat,
            },
            Action::assert(Assertion::Controls {
                player: P0,
                card: "Frenzied Raptor",
                count: 1,
            }),
            Action::assert(Assertion::Counters {
                player: P0,
                card: "Frenzied Raptor",
                kind: CounterKind::Finality,
                count: 1,
            }),
            Action::assert(Assertion::Count {
                player: P0,
                zone: Zone::Exile,
                card: Some(Card::ScytheclawRaptor),
                count: 0,
            }),
            Action::assert(Assertion::Count {
                player: P1,
                zone: Zone::Exile,
                card: Some(Card::ScytheclawRaptor),
                count: 1,
            }),
        ]),
        Scenario::new("A Dinosaur recast from hand after Unsummon has no finality counter")
            .interaction(&[Card::Unsummon, Card::VolcanicIsland])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::IntrepidPaleontologist,
                    Card::VolcanicIsland,
                    Card::VolcanicIsland,
                    Card::VolcanicIsland,
                    Card::VolcanicIsland,
                    Card::VolcanicIsland,
                    Card::VolcanicIsland,
                    Card::VolcanicIsland,
                    Card::VolcanicIsland,
                    Card::VolcanicIsland,
                ],
            )
            .hand(P0, &[Card::Unsummon])
            .graveyard(P0, &["Frenzied Raptor"])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::activate(P0, Card::IntrepidPaleontologist, 1),
                Action::pass(P0),
                Action::cast(P0, "Frenzied Raptor"),
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, Card::Unsummon),
                Action::choose(P0, DecisionKind::Target, "Frenzied Raptor"),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, "Frenzied Raptor"),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Frenzied Raptor",
                    count: 1,
                }),
                Action::assert(Assertion::Counters {
                    player: P0,
                    card: "Frenzied Raptor",
                    kind: CounterKind::Finality,
                    count: 0,
                }),
            ]),
    ];
}
