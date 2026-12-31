// Generated from the card store by `just card header`: notes go below the end marker.
//! Yixlid Jailer {1}{B}
//! Creature — Zombie Wizard, 2/1
//!
//! Cards in graveyards lose all abilities.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YixlidJailer
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Everywhere(Filter::InZone(Zone::Graveyard)),
        condition: None,
        modifications: &[Modification::LoseAllAbilities],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("midnight reaper still triggers when it dies with yixlid jailer")
            .interaction(&["Midnight Reaper", "Wrath of God"])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &["Midnight Reaper", "Plains", "Plains", "Plains", "Plains"],
            )
            .hand(P0, &["Wrath of God"])
            .library(P0, &["Island"; 20])
            .battlefield(P1, &["Yixlid Jailer"])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::cast(P0, "Wrath of God"),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Midnight Reaper"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some("Yixlid Jailer"),
                    count: 1,
                }),
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 19,
                }),
            ]),
        Scenario::new("yixlid jailer stops a milled emrakul from shuffling")
            .interaction(&["Thought Scour", "Emrakul, the Aeons Torn"])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &["Island"; 1])
            .hand(P0, &["Thought Scour"])
            .library(
                P0,
                &[
                    "Emrakul, the Aeons Torn",
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                ],
            )
            .battlefield(P1, &["Yixlid Jailer"])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::cast(P0, "Thought Scour"),
                Action::answer(P0, DecisionKind::Target, Pick::Player { player: P0 }),
                Action::pass(P0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Emrakul, the Aeons Torn"),
                    count: 1,
                }),
            ]),
        Scenario::new("Gravecrawler can be cast again once it leaves")
            .interaction(&["Gravecrawler", "Lightning Bolt", "Walking Corpse"])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &["Swamp", "Swamp", "Swamp", "Swamp"])
            .hand(P0, &["Yixlid Jailer"])
            .library(P0, &[Card::Island; 10])
            .battlefield(P1, &["Walking Corpse", "Swamp", "Mountain"])
            .hand(P1, &["Lightning Bolt", "Lightning Bolt"])
            .graveyard(P1, &["Gravecrawler"])
            .library(P1, &[Card::Island; 10])
            .actions(&[
                Action::cast(P0, "Yixlid Jailer"),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P1),
                Action::cast(P1, "Lightning Bolt"),
                Action::choose(P1, DecisionKind::Target, "Yixlid Jailer"),
                Action::pass(P1),
                Action::pass(P1),
                Action::cast(P1, "Gravecrawler"),
                Action::pass(P1),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some("Yixlid Jailer"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some("Lightning Bolt"),
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: "Gravecrawler",
                    count: 1,
                }),
            ]),
        Scenario::new("a creature returned from a graveyard has its enters ability")
            .interaction(&["Seasoned Pyromancer", "Unearth", "Lightning Bolt"])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &["Swamp", "Swamp"])
            .hand(P0, &["Yixlid Jailer"])
            .library(P0, &[Card::Island; 10])
            .battlefield(P1, &["Swamp"])
            .hand(P1, &["Lightning Bolt", "Lightning Bolt", "Unearth"])
            .graveyard(P1, &["Seasoned Pyromancer"])
            .library(P1, &[Card::Island; 10])
            .actions(&[
                Action::cast(P0, "Yixlid Jailer"),
                Action::cast(P1, "Unearth"),
                Action::choose(P1, DecisionKind::ChooseObject, "Lightning Bolt"),
                Action::choose(P1, DecisionKind::ChooseObject, "Lightning Bolt"),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Yixlid Jailer",
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P1,
                    card: "Seasoned Pyromancer",
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some("Unearth"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some("Lightning Bolt"),
                    count: 2,
                }),
            ]),
        Scenario::new("a dredge card can still be returned to hand")
            .interaction(&["Cemetery Recruitment", "Golgari Brownscale"])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &["Swamp", "Swamp"])
            .hand(P0, &["Yixlid Jailer"])
            .library(P0, &[Card::Island; 10])
            .battlefield(P1, &["Swamp", "Swamp"])
            .hand(P1, &["Cemetery Recruitment"])
            .graveyard(P1, &["Golgari Brownscale"])
            .library(P1, &[Card::Island; 10])
            .actions(&[
                Action::cast(P0, "Yixlid Jailer"),
                Action::cast(P1, "Cemetery Recruitment"),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Yixlid Jailer",
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Hand,
                    card: Some("Golgari Brownscale"),
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Graveyard,
                    card: Some("Cemetery Recruitment"),
                    count: 1,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 20,
                }),
            ]),
        // Filth's swampwalk and the Jailer's loss of abilities are both layer 6 effects. The
        // Jailer's applies first, since Filth's depends on it (CR 613.8a).
        Scenario::new("a Filth that loses its abilities grants no swampwalk")
            .interaction(&["Filth", "Silvercoat Lion"])
            .battlefield(P0, &[Card::Swamp, Card::Swamp])
            .hand(P0, &[Card::YixlidJailer])
            .battlefield(P1, &["Silvercoat Lion", Card::Swamp])
            .graveyard(P1, &["Filth"])
            .actions(&[
                ME.casts(Card::YixlidJailer),
                Resolve,
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                Action::choose(P1, DecisionKind::Attacker, "Silvercoat Lion"),
                Action::choose(P0, DecisionKind::Blocker, Card::YixlidJailer),
                advance_to(2, TurnStep::EndOfCombat),
                ME.life(20),
                ME.controls(Card::YixlidJailer, 0),
            ]),
    ];
}
