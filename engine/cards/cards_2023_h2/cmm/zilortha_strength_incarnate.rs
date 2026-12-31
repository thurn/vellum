// Generated from the card store by `just card header`: notes go below the end marker.
//! Zilortha, Strength Incarnate {3}{R}{G}
//! Legendary Creature — Dinosaur, 7/3
//!
//! Trample
//! Lethal damage dealt to creatures you control is determined by their power rather than their
//! toughness.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZilorthaStrengthIncarnate
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::OfPermanents {
            permanents: permanents(creature_you_control()),
            rule: PermanentRule::LethalDamageByPower,
        },
        when: When::AsUsual,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("each player's zilortha makes a maned serval's damage lethal by power")
            .interaction(&["Maned Serval"])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &["Zilortha, Strength Incarnate", "Maned Serval"])
            .library(P0, &["Island"; 20])
            .battlefield(P1, &["Zilortha, Strength Incarnate", "Maned Serval"])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::choose(P0, DecisionKind::Attacker, "Maned Serval"),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::choose(P1, DecisionKind::Blocker, "Maned Serval"),
                Action::answer(P1, DecisionKind::Blocker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::EndOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Maned Serval"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some("Maned Serval"),
                    count: 1,
                }),
            ]),
        Scenario::new("damage is checked against toughness again once zilortha leaves")
            .interaction(&["Savai Sabertooth", "Drannith Healer", "Murder"])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &["Zilortha, Strength Incarnate", "Savai Sabertooth"])
            .library(P0, &["Island"; 20])
            .battlefield(P1, &["Drannith Healer", "Swamp", "Swamp", "Swamp"])
            .hand(P1, &["Murder"])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::choose(P0, DecisionKind::Attacker, "Savai Sabertooth"),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::pass(P1),
                Action::choose(P1, DecisionKind::Blocker, "Drannith Healer"),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::cast(P1, "Murder"),
                Action::choose(P1, DecisionKind::Target, "Zilortha, Strength Incarnate"),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Zilortha, Strength Incarnate"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Savai Sabertooth"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some("Drannith Healer"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some("Murder"),
                    count: 1,
                }),
            ]),
        Scenario::new("zilortha makes flame spill's damage lethal by power")
            .interaction(&["Savai Sabertooth", "Flame Spill"])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &["Zilortha, Strength Incarnate", "Savai Sabertooth"])
            .library(P0, &["Island"; 20])
            .battlefield(P1, &["Mountain", "Mountain", "Mountain"])
            .hand(P1, &["Flame Spill"])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::pass(P1),
                Action::pass(P1),
                Action::cast(P1, "Flame Spill"),
                Action::choose(P1, DecisionKind::Target, "Savai Sabertooth"),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::EndOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Savai Sabertooth"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some("Flame Spill"),
                    count: 1,
                }),
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 19,
                }),
            ]),
        Scenario::new("zilortha makes combat damage lethal by power")
            .interaction(&["Savai Sabertooth", "Drannith Healer"])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &["Zilortha, Strength Incarnate", "Savai Sabertooth"])
            .library(P0, &["Island"; 20])
            .battlefield(P1, &["Drannith Healer"])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::choose(P0, DecisionKind::Attacker, "Savai Sabertooth"),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::choose(P1, DecisionKind::Blocker, "Drannith Healer"),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::EndOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Savai Sabertooth"),
                    count: 0,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some("Drannith Healer"),
                    count: 1,
                }),
            ]),
    ];
}
