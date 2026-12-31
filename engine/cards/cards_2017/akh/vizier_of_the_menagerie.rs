// Generated from the card store by `just card header`: notes go below the end marker.
//! Vizier of the Menagerie {3}{G}
//! Creature — Snake Cleric, 3/4
//!
//! You may look at the top card of your library any time.
//! You may cast creature spells from the top of your library.
//! You can spend mana of any type to cast creature spells.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VizierOfTheMenagerie
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::LOOK_AT_TOP_OF_LIBRARY),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastFromLibraryTop {
                spells: creature(),
                pay_life: false,
            },
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::SpendAnyTypeToCast(creature()),
            when: When::AsUsual,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("green mana casts a red creature")
            .interaction(&["Bloodcrazed Goblin"])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &["Vizier of the Menagerie", "Forest"])
            .hand(P0, &["Bloodcrazed Goblin"])
            .library(P0, &[Card::Island; 10])
            .library(P1, &[Card::Island; 10])
            .actions(&[
                Action::cast(P0, "Bloodcrazed Goblin"),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Bloodcrazed Goblin",
                    count: 1,
                }),
            ]),
        Scenario::new("a flash creature on top is cast from the library")
            .interaction(&["Skylasher"])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &["Vizier of the Menagerie", "Mountain", "Mountain"])
            .library(P0, &["Skylasher"])
            .actions(&[
                Action::pass(P0),
                Action::cast(P0, "Skylasher"),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::DeclareAttackers,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Skylasher",
                    count: 1,
                }),
            ]),
        Scenario::new("a creature given flash is cast from the top of the library")
            .interaction(&["Llanowar Elves", "Yeva, Nature's Herald"])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    "Vizier of the Menagerie",
                    "Yeva, Nature's Herald",
                    "Mountain",
                ],
            )
            .library(P0, &["Llanowar Elves"])
            .actions(&[
                Action::pass(P0),
                Action::cast(P0, "Llanowar Elves"),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::DeclareAttackers,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: "Llanowar Elves",
                    count: 1,
                }),
            ]),
        Scenario::new("a noncreature spell is cast with its own mana beside it")
            .interaction(&["Banners Raised"])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &["Vizier of the Menagerie", "Mountain"])
            .hand(P0, &["Banners Raised"])
            .library(P0, &[Card::Island; 10])
            .library(P1, &[Card::Island; 10])
            .actions(&[
                Action::cast(P0, "Banners Raised"),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::BeginningOfCombat,
                },
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: "Vizier of the Menagerie",
                    token: false,
                    power: 4,
                    toughness: 4,
                }),
            ]),
    ];
}
