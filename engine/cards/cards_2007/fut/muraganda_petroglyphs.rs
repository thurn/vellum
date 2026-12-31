// Generated from the card store by `just card header`: notes go below the end marker.
//! Muraganda Petroglyphs {3}{G}
//! Enchantment
//!
//! Creatures with no abilities get +2/+2.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MuragandaPetroglyphs
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[creature(), Filter::NoAbilities])),
        condition: None,
        modifications: &[Modification::ModifyPt(2, 2)],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("petroglyphs skips a creature that an aura gave an ability")
            .interaction(&["Runeclaw Bear", "Rancor", "Dehydration"])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    "Forest",
                    "Forest",
                    "Forest",
                    "Forest",
                    "Forest",
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                    "Island",
                    "Muraganda Petroglyphs",
                    "Grizzly Bears",
                    "Runeclaw Bear",
                ],
            )
            .hand(P0, &["Rancor", "Dehydration"])
            .library(P0, &["Island"; 20])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::cast(P0, "Rancor"),
                Action::choose(P0, DecisionKind::Target, "Grizzly Bears"),
                Action::cast(P0, "Dehydration"),
                Action::choose(P0, DecisionKind::Target, "Runeclaw Bear"),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: "Grizzly Bears",
                    token: false,
                    power: 4,
                    toughness: 2,
                }),
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: "Runeclaw Bear",
                    token: false,
                    power: 4,
                    toughness: 4,
                }),
            ]),
        Scenario::new("petroglyphs pumps a creature once ovinize takes its abilities")
            .interaction(&["Ovinize", "Goblin Guide"])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &["Island", "Island", "Muraganda Petroglyphs"])
            .hand(P0, &["Ovinize"])
            .library(P0, &["Island"; 20])
            .battlefield(P1, &["Goblin Guide"])
            .library(P1, &["Island"; 20])
            .actions(&[
                Action::cast(P0, "Ovinize"),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Pt {
                    player: P1,
                    card: "Goblin Guide",
                    token: false,
                    power: 2,
                    toughness: 3,
                }),
            ]),
    ];
}
