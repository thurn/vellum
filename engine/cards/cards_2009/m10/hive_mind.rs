// Generated from the card store by `just card header`: notes go below the end marker.
//! Hive Mind {5}{U}
//! Enchantment
//!
//! Whenever a player casts an instant or sorcery spell, each other player copies that spell. Each
//! of those players may choose new targets for their copy.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HiveMind
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::EachPlayer, instant_or_sorcery())).effect(
            &Effect::ForEachPlayer {
                players: Players::EachOther(&Players::ControllerOf(Objects::TriggeredOn)),
                starting_with_you: false,
                effect: &copy_spell_for(Players::ThatPlayer, Objects::TriggeredOn),
            },
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Hive Mind copies a spell that gains life from landfall")
                .interaction(&["Rest for the Weary"])
                .seed(0)
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(P0, &["Plains", "Plains"])
                .hand(P0, &["Rest for the Weary"])
                .library(
                    P0,
                    &[
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island",
                    ],
                )
                .battlefield(P1, &["Hive Mind"])
                .library(
                    P1,
                    &[
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island", "Island",
                        "Island", "Island", "Island", "Island", "Island", "Island",
                    ],
                )
                .actions(&[
                    Action::pass(P0),
                    Action::pass(P0),
                    Action::cast(P0, "Rest for the Weary"),
                    Action::answer(P0, DecisionKind::Target, Pick::Player { player: P0 }),
                    Action::answer(P1, DecisionKind::Target, Pick::Player { player: P1 }),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some("Rest for the Weary"),
                        count: 1,
                    }),
                    Action::assert(Assertion::Life {
                        player: P0,
                        life: 24,
                    }),
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 24,
                    }),
                ]),
        ];
}
