// Generated from the card store by `just card header`: notes go below the end marker.
//! Battlefield Thaumaturge {1}{U}
//! Creature — Human Wizard, 2/1
//!
//! Each instant and sorcery spell you cast costs {1} less to cast for each creature it targets.
//! Heroic — Whenever you cast a spell that targets this creature, this creature gains hexproof
//! until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BattlefieldThaumaturge
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            instant_or_sorcery(),
            SpellCost::LessPerCreatureTarget(1),
        )),
        Ability::triggered(&Trigger::casts(Players::You, targets_this()))
            .heroic()
            .effect(&modify(
                this(),
                &[Modification::AddKeywords(Keywords::HEXPROOF)],
                Duration::EndOfTurn,
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const THAUMATURGE: &str = Card::BattlefieldThaumaturge;
    const WRAP: &str = Card::WrapInFlames;
    const PRESENCE: &str = Card::AjanisPresence;

    pub const SCENARIOS: &[Scenario] = &[
        // {3}{R} less {1} for each targeted creature: targeting two creatures costs {1}{R}.
        Scenario::new("reduces instant or sorcery cost by 1 per targeted creature")
            .interaction(&[WRAP])
            .battlefield(P0, &[THAUMATURGE, Card::Mountain, Card::Mountain])
            .battlefield(P1, &[Prop::Vanilla, Prop::Flier])
            .hand(P0, &[WRAP])
            .actions(&[
                ME.casts(WRAP),
                ME.deciding(DecisionKind::TargetCount, 2),
                ME.answers(DecisionKind::TargetCount, Pick::Number { n: 2 }),
                ME.targets(Prop::Vanilla),
                ME.targets(Prop::Flier),
                ME.tapped(Card::Mountain, 2),
                Resolve,
                ME.has(Zone::Graveyard, WRAP, 1),
            ]),
        // {W} + Strive {2}{W} less {2} for two creature targets = {W}{W}; heroic triggers on self.
        Scenario::new("reduces strive cost and triggers heroic when targeting itself")
            .interaction(&[PRESENCE])
            .battlefield(
                P0,
                &[THAUMATURGE, Prop::Vanilla, Card::Plains, Card::Plains],
            )
            .battlefield(P1, &[Prop::Flier])
            .hand(P0, &[PRESENCE])
            .actions(&[
                ME.casts(PRESENCE),
                ME.answers(DecisionKind::TargetCount, Pick::Number { n: 2 }),
                ME.targets(THAUMATURGE),
                ME.targets(Prop::Vanilla),
                ME.tapped(Card::Plains, 2),
                // Heroic resolves above Ajani's Presence.
                stack(2),
                Resolve,
                stack(1),
                Resolve,
                ME.pt(THAUMATURGE, 3, 2),
                ME.pt(Prop::Vanilla, 3, 2),
            ]),
        Scenario::new("testsingletargetreduction")
            .titled(
                "Battlefield Thaumaturge reduces an instant by one for its single target creature",
            )
            .interaction(&["Akroan Skyguard", "Lightning Strike"])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(P0, &["Battlefield Thaumaturge", "Mountain", "Island"])
            .hand(P0, &["Lightning Strike"])
            .library(P0, &["Island"; 20])
            .battlefield(P1, &["Akroan Skyguard"])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P0),
                Action::answer(P1, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P1),
                Action::cast(P0, "Lightning Strike"),
                Action::choose(P0, DecisionKind::Target, "Akroan Skyguard"),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Battlefield Thaumaturge",
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: "Akroan Skyguard",
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some("Akroan Skyguard"),
                    count: 1,
                }),
                Action::assert(Assertion::Tapped {
                    player: P0,
                    card: "Mountain",
                    count: 1,
                }),
                Action::assert(Assertion::Tapped {
                    player: P1,
                    card: "Mountain",
                    count: 0,
                }),
                Action::assert(Assertion::Tapped {
                    player: P0,
                    card: "Island",
                    count: 0,
                }),
                Action::assert(Assertion::Tapped {
                    player: P1,
                    card: "Island",
                    count: 0,
                }),
            ]),
        Scenario::new("teststrivetargetingreduction1")
            .titled("Battlefield Thaumaturge reduces a strive spell for each creature it targets")
            .interaction(&[
                "Battlewise Hoplite",
                "Pharika's Chosen",
                "Silence the Believers",
            ])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    "Battlefield Thaumaturge",
                    "Swamp",
                    "Swamp",
                    "Swamp",
                    "Forest",
                    "Forest",
                    "Forest",
                    "Forest",
                    "Pharika's Chosen",
                ],
            )
            .hand(P0, &["Silence the Believers"])
            .library(P0, &["Island"; 20])
            .battlefield(P1, &["Battlewise Hoplite"])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P1),
                Action::cast(P0, "Silence the Believers"),
                Action::answer(P0, DecisionKind::TargetCount, Pick::Number { n: 2 }),
                Action::choose(P0, DecisionKind::Target, "Pharika's Chosen"),
                Action::choose(P0, DecisionKind::Target, "Battlewise Hoplite"),
                Action::pass(P1),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some("Pharika's Chosen"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some("Pharika's Chosen"),
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some("Battlewise Hoplite"),
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some("Battlewise Hoplite"),
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Pharika's Chosen",
                    count: 0,
                }),
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: "Battlewise Hoplite",
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Pharika's Chosen"),
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some("Battlewise Hoplite"),
                    count: 0,
                }),
                Action::assert(Assertion::Tapped {
                    player: P0,
                    card: "Swamp",
                    count: 3,
                }),
                Action::assert(Assertion::Tapped {
                    player: P1,
                    card: "Swamp",
                    count: 0,
                }),
                Action::assert(Assertion::Tapped {
                    player: P0,
                    card: "Forest",
                    count: 2,
                }),
                Action::assert(Assertion::Tapped {
                    player: P1,
                    card: "Forest",
                    count: 0,
                }),
                Action::assert(Assertion::Tapped {
                    player: P0,
                    card: "Forest",
                    count: 2,
                }),
                Action::assert(Assertion::Tapped {
                    player: P1,
                    card: "Forest",
                    count: 0,
                }),
            ]),
        Scenario::new("testtargetnoncreature")
            .titled(
                "Battlefield Thaumaturge gives no reduction for a target that is not a creature",
            )
            .interaction(&["Fade into Antiquity", "Heliod, God of the Sun"])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &["Battlefield Thaumaturge", "Forest", "Forest", "Forest"],
            )
            .hand(P0, &["Fade into Antiquity"])
            .library(P0, &["Island"; 20])
            .battlefield(P1, &["Heliod, God of the Sun"])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::cast(P0, "Fade into Antiquity"),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Battlefield Thaumaturge",
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: "Heliod, God of the Sun",
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some("Heliod, God of the Sun"),
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Exile,
                    card: Some("Heliod, God of the Sun"),
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some("Heliod, God of the Sun"),
                    count: 1,
                }),
                Action::assert(Assertion::Tapped {
                    player: P0,
                    card: "Forest",
                    count: 3,
                }),
                Action::assert(Assertion::Tapped {
                    player: P1,
                    card: "Forest",
                    count: 0,
                }),
            ]),
    ];
}
