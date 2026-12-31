// Generated from the card store by `just card header`: notes go below the end marker.
//! Cruel Reality {5}{B}{B}
//! Enchantment — Aura Curse
//!
//! Enchant player
//! At the beginning of enchanted player's upkeep, that player sacrifices a creature or planeswalker
//! of their choice. If the player can't, they lose 5 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::CruelReality
    .abilities(&[
        Ability::spell().target(&TargetSpec::player()),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::Enchanted)).effect(&sequence(
            &[
                sacrifice_chosen(
                    that_player(),
                    Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
                    1,
                ),
                lose_life(Players::Unable, 5),
            ],
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
Scenario::new("cruelrealityhasbothcreatureandpwchoosepw")
.titled("Cruel Reality's controller of creatures and planeswalkers chooses what to sacrifice")
.interaction(&["Ugin, the Spirit Dragon"])
    .seed(0)
    .at(1, P0, TurnStep::Upkeep)
    .battlefield(P0, &["Swamp", "Swamp", "Swamp", "Swamp", "Swamp", "Swamp", "Swamp"])
    .hand(P0, &["Cruel Reality"])
    .library(P0, &["Island"; 20])
    .battlefield(P1, &["Ugin, the Spirit Dragon", "Memnite"])
    .library(P1, &["Island"; 20])
    .actions(&[
        Action::cast(P0, "Cruel Reality"),
        Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
        Action::choose(P1, DecisionKind::ChooseObject, "Ugin, the Spirit Dragon"),
        Action::AdvanceTo { turn: 2, step: TurnStep::PrecombatMain },
        Action::assert(Assertion::Count { player: P1, zone: Zone::Graveyard, card: Some("Ugin, the Spirit Dragon"), count: 1 }),
        Action::assert(Assertion::Controls { player: P1, card: "Memnite", count: 1 }),
        Action::assert(Assertion::Controls { player: P0, card: "Cruel Reality", count: 1 }),
        Action::assert(Assertion::Life { player: P1, life: 20 }),
    ]),
Scenario::new("cruelrealitynocreatureorpwforceslifeloss")
.titled("Cruel Reality makes a player with no creature or planeswalker lose 5 life")
.interaction(&["Ghostly Prison"])
    .seed(0)
    .at(1, P0, TurnStep::Upkeep)
    .battlefield(P0, &["Swamp", "Swamp", "Swamp", "Swamp", "Swamp", "Swamp", "Swamp"])
    .hand(P0, &["Cruel Reality"])
    .library(P0, &["Island"; 20])
    .battlefield(P1, &["Ghostly Prison"])
    .library(P1, &["Island"; 20])
    .actions(&[
        Action::cast(P0, "Cruel Reality"),
        Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
        Action::AdvanceTo { turn: 2, step: TurnStep::PrecombatMain },
        Action::assert(Assertion::Controls { player: P1, card: "Ghostly Prison", count: 1 }),
        Action::assert(Assertion::Controls { player: P0, card: "Cruel Reality", count: 1 }),
        Action::assert(Assertion::Life { player: P1, life: 15 }),
    ]),
];
}
