// Generated from the card store by `just card header`: notes go below the end marker.
//! Akoum Warrior {5}{R}
//! Creature — Minotaur Warrior, 4/5
//!
//! Trample
//!
//! Akoum Teeth
//! Land
//!
//! This land enters tapped.
//! {T}: Add {R}.
// End of the generated card header.
// Provisional (unread 1e8ab97b06ae, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::AkoumWarrior,
    PrintedShape::AkoumWarrior,
    &[
        Printed::AkoumWarrior.keywords(Keywords::TRAMPLE),
        Printed::AkoumTeeth.abilities(&[
            Ability::replacing(&Replacement::ENTERS_TAPPED),
            Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
        ]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
Scenario::new("test-exileandreturntobattlefield-ascreature")
.titled("a modal double-faced creature flickered by Venser returns as its front face")
.interaction(&["Venser, the Sojourner"])
    .seed(0)
    .at(1, P0, TurnStep::Upkeep)
    .battlefield(P0, &["Venser, the Sojourner", "Mountain", "Mountain", "Mountain", "Mountain", "Mountain", "Mountain"])
    .hand(P0, &["Akoum Warrior"])
    .library(P0, &["Island"; 20])
    .library(P1, &["Island"; 20])
    .actions(&[
        Action::AdvanceTo { turn: 1, step: TurnStep::PrecombatMain },
        Action::cast(P0, "Akoum Warrior"),
        Action::AdvanceTo { turn: 1, step: TurnStep::PrecombatMain },
        Action::pass(P0),
        Action::AdvanceTo { turn: 1, step: TurnStep::PrecombatMain },
        Action::assert(Assertion::Controls { player: P0, card: "Akoum Warrior", count: 1 }),
        Action::activate(P0, "Venser, the Sojourner", 0),
        Action::choose(P0, DecisionKind::Target, "Akoum Warrior"),
        Action::AdvanceTo { turn: 1, step: TurnStep::PrecombatMain },
        Action::pass(P0),
        Action::AdvanceTo { turn: 1, step: TurnStep::PrecombatMain },
        Action::assert(Assertion::Controls { player: P0, card: "Akoum Warrior", count: 0 }),
        Action::assert(Assertion::Count { player: P0, zone: Zone::Exile, card: Some("Akoum Warrior"), count: 1 }),
        Action::assert(Assertion::Count { player: P1, zone: Zone::Exile, card: Some("Akoum Warrior"), count: 0 }),
        Action::pass(P0),
        Action::AdvanceTo { turn: 2, step: TurnStep::PrecombatMain },
        Action::assert(Assertion::Controls { player: P0, card: "Akoum Warrior", count: 1 }),
        Action::assert(Assertion::Count { player: P0, zone: Zone::Exile, card: Some("Akoum Warrior"), count: 0 }),
        Action::assert(Assertion::Count { player: P1, zone: Zone::Exile, card: Some("Akoum Warrior"), count: 0 }),
        Action::pass(P1),
        Action::pass(P1),
        Action::AdvanceTo { turn: 2, step: TurnStep::End },
    ]),
Scenario::new("test-copy-asclonefrompermanent")
.titled("Clone copies the face of a modal double-faced creature that is on the battlefield")
.interaction(&["Clone"])
    .seed(0)
    .at(1, P0, TurnStep::Upkeep)
    .battlefield(P0, &["Mountain", "Mountain", "Mountain", "Mountain", "Mountain", "Mountain", "Island", "Island", "Island", "Island"])
    .hand(P0, &["Akoum Warrior", "Clone"])
    .library(P0, &["Island"; 20])
    .library(P1, &["Island"; 20])
    .actions(&[
        Action::AdvanceTo { turn: 1, step: TurnStep::PrecombatMain },
        Action::activate(P0, "Mountain", 0),
        Action::AdvanceTo { turn: 1, step: TurnStep::PrecombatMain },
        Action::activate(P0, "Mountain", 0),
        Action::AdvanceTo { turn: 1, step: TurnStep::PrecombatMain },
        Action::activate(P0, "Mountain", 0),
        Action::AdvanceTo { turn: 1, step: TurnStep::PrecombatMain },
        Action::activate(P0, "Mountain", 0),
        Action::AdvanceTo { turn: 1, step: TurnStep::PrecombatMain },
        Action::activate(P0, "Mountain", 0),
        Action::AdvanceTo { turn: 1, step: TurnStep::PrecombatMain },
        Action::activate(P0, "Mountain", 0),
        Action::AdvanceTo { turn: 1, step: TurnStep::PrecombatMain },
        Action::cast(P0, "Akoum Warrior"),
        Action::answer(P0, DecisionKind::PaymentPlan, Pick::Plan { i: 0 }),
        Action::AdvanceTo { turn: 1, step: TurnStep::PrecombatMain },
        Action::pass(P0),
        Action::AdvanceTo { turn: 1, step: TurnStep::PrecombatMain },
        Action::cast(P0, "Clone"),
        Action::AdvanceTo { turn: 1, step: TurnStep::PrecombatMain },
        Action::pass(P0),
        Action::choose(P0, DecisionKind::ChooseUpTo, "Akoum Warrior"),
        Action::AdvanceTo { turn: 1, step: TurnStep::PrecombatMain },
        Action::assert(Assertion::Controls { player: P0, card: "Akoum Warrior", count: 2 }),
        Action::pass(P0),
        Action::AdvanceTo { turn: 1, step: TurnStep::End },
    ]),
Scenario::new("test-findmovedpermanentbycard")
.titled("a modal double-faced creature put in by Sneak Attack has haste and is sacrificed at end of turn")
.interaction(&["Sneak Attack"])
    .seed(0)
    .at(1, P0, TurnStep::Upkeep)
    .battlefield(P0, &["Sneak Attack", "Mountain"])
    .hand(P0, &["Akoum Warrior"])
    .library(P0, &["Island"; 20])
    .library(P1, &["Island"; 20])
    .actions(&[
        Action::pass(P0),
        Action::pass(P0),
        Action::AdvanceTo { turn: 1, step: TurnStep::PrecombatMain },
        Action::activate(P0, "Sneak Attack", 0),
        Action::AdvanceTo { turn: 1, step: TurnStep::PrecombatMain },
        Action::pass(P0),
        Action::choose(P0, DecisionKind::ChooseUpTo, "Akoum Warrior"),
        Action::AdvanceTo { turn: 1, step: TurnStep::PrecombatMain },
        Action::assert(Assertion::Controls { player: P0, card: "Akoum Warrior", count: 1 }),
        Action::assert(Assertion::PermanentState { object: SnapshotRef { zone: Zone::Battlefield, player: P0, name: Some("Akoum Warrior"), index: 0 }, state: vellum_scenario_types::PermanentState { colors: vellum_card::Colors(8), types: vellum_card::Types(4), subtypes: vellum_card::Subtypes([0, 0, 0, 0, 0, 2199023255552, 0, 0, 4096]), all_creature_types: false, keywords: vellum_card::Keywords(2052), damage: 0, attached_to: None, enchanted_player: None, pt: Some((4, 5)) } }),
        Action::pass(P0),
        Action::answer(P0, DecisionKind::Attacker, Pick::Done),
        Action::AdvanceTo { turn: 2, step: TurnStep::PrecombatMain },
        Action::assert(Assertion::Controls { player: P0, card: "Akoum Warrior", count: 0 }),
        Action::pass(P1),
        Action::pass(P1),
        Action::AdvanceTo { turn: 2, step: TurnStep::End },
    ]),
Scenario::new("test-graveyard-mustapplycardtypes")
.titled("a modal double-faced creature returned by Refurbish is an artifact under Biotransference")
.interaction(&["Biotransference", "Refurbish"])
    .seed(0)
    .at(1, P0, TurnStep::Upkeep)
    .battlefield(P0, &["Biotransference", "Plains", "Plains", "Plains", "Plains"])
    .hand(P0, &["Refurbish"])
    .graveyard(P0, &["Akoum Warrior"])
    .library(P0, &["Island"; 20])
    .library(P1, &["Island"; 20])
    .actions(&[
        Action::AdvanceTo { turn: 1, step: TurnStep::PrecombatMain },
        Action::cast(P0, "Refurbish"),
        Action::AdvanceTo { turn: 1, step: TurnStep::PrecombatMain },
        Action::pass(P0),
        Action::AdvanceTo { turn: 1, step: TurnStep::PrecombatMain },
        Action::assert(Assertion::Controls { player: P0, card: "Akoum Warrior", count: 1 }),
        Action::assert(Assertion::PermanentState { object: SnapshotRef { zone: Zone::Battlefield, player: P0, name: Some("Akoum Warrior"), index: 0 }, state: vellum_scenario_types::PermanentState { colors: vellum_card::Colors(8), types: vellum_card::Types(5), subtypes: vellum_card::Subtypes([0, 0, 0, 0, 0, 2199023255552, 0, 0, 4096]), all_creature_types: false, keywords: vellum_card::Keywords(2048), damage: 0, attached_to: None, enchanted_player: None, pt: Some((4, 5)) } }),
    ]),
Scenario::new("test-exileassecondside")
.titled("a modal double-faced card exiled as its land returns as its front face after Flickerwisp")
.interaction(&["Flickerwisp"])
    .seed(0)
    .at(1, P0, TurnStep::Upkeep)
    .battlefield(P0, &["Plains", "Plains", "Plains", "Mountain", "Mountain", "Mountain", "Mountain", "Mountain", "Mountain"])
    .hand(P0, &["Flickerwisp", "Akoum Warrior"])
    .library(P0, &["Island"; 20])
    .library(P1, &["Island"; 20])
    .actions(&[
        Action::AdvanceTo { turn: 1, step: TurnStep::PrecombatMain },
        Action::PlayLand { player: P0, card: "Akoum Warrior" },
        Action::AdvanceTo { turn: 1, step: TurnStep::PrecombatMain },
        Action::assert(Assertion::Controls { player: P0, card: "Akoum Warrior", count: 0 }),
        Action::assert(Assertion::Controls { player: P0, card: "Akoum Teeth", count: 1 }),
        Action::cast(P0, "Flickerwisp"),
        Action::AdvanceTo { turn: 1, step: TurnStep::PrecombatMain },
        Action::pass(P0),
        Action::choose(P0, DecisionKind::Target, "Akoum Teeth"),
        Action::AdvanceTo { turn: 1, step: TurnStep::PrecombatMain },
        Action::pass(P0),
        Action::AdvanceTo { turn: 1, step: TurnStep::PrecombatMain },
        Action::assert(Assertion::Controls { player: P0, card: "Akoum Warrior", count: 0 }),
        Action::assert(Assertion::Controls { player: P0, card: "Akoum Teeth", count: 0 }),
        Action::assert(Assertion::Count { player: P0, zone: Zone::Exile, card: Some("Akoum Warrior"), count: 1 }),
        Action::assert(Assertion::Count { player: P1, zone: Zone::Exile, card: Some("Akoum Warrior"), count: 0 }),
        Action::assert(Assertion::Count { player: P0, zone: Zone::Exile, card: Some("Akoum Teeth"), count: 0 }),
        Action::assert(Assertion::Count { player: P1, zone: Zone::Exile, card: Some("Akoum Teeth"), count: 0 }),
        Action::pass(P0),
        Action::AdvanceTo { turn: 2, step: TurnStep::PrecombatMain },
        Action::assert(Assertion::Controls { player: P0, card: "Akoum Warrior", count: 1 }),
        Action::assert(Assertion::Controls { player: P0, card: "Akoum Teeth", count: 0 }),
        Action::assert(Assertion::Count { player: P0, zone: Zone::Exile, card: Some("Akoum Warrior"), count: 0 }),
        Action::assert(Assertion::Count { player: P1, zone: Zone::Exile, card: Some("Akoum Warrior"), count: 0 }),
        Action::assert(Assertion::Count { player: P0, zone: Zone::Exile, card: Some("Akoum Teeth"), count: 0 }),
        Action::assert(Assertion::Count { player: P1, zone: Zone::Exile, card: Some("Akoum Teeth"), count: 0 }),
        Action::pass(P1),
        Action::pass(P1),
        Action::AdvanceTo { turn: 2, step: TurnStep::End },
    ]),
];
}
