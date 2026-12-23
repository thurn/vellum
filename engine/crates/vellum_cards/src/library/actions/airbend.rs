//! Airbend ([CR 701.65](https://yawgatog.com/resources/magic-rules/#R70165)).

use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM};

use crate::names;

const LESSON: &str = names::AIRBENDING_LESSON;
const AANG: &str = names::AANG_SWIFT_SAVIOR;
const APPA: &str = names::APPA_STEADFAST_GUARDIAN;
const ANGEL: &str = names::SERRA_ANGEL;
const ELEMENTAL: &str = names::AIR_ELEMENTAL;
const SQUELCHER: &str = names::HEXING_SQUELCHER;

/// The owner of an airbent card may cast it from exile
/// ([CR 701.65a](https://yawgatog.com/resources/magic-rules/#R70165a)): "for as long as it
/// remains exiled, its owner may cast it by paying {2} rather than paying its mana cost." The
/// opponent's two Islands couldn't pay Serra Angel's {3}{W}{W}.
pub const SCENARIOS: &[Scenario] = &[
    Scenario::new("The owner of an airbent creature casts it from exile for two mana")
        .battlefield(P0, &[names::PLAINS; 3])
        .hand(P0, &[LESSON])
        .library(P0, &[names::ISLAND; 2])
        .battlefield(P1, &[ANGEL, names::ISLAND, names::ISLAND])
        .library(P1, &[names::ISLAND; 2])
        .actions(&[
            ME.casts(LESSON),
            Resolve,
            THEM.has(Zone::Exile, ANGEL, 1),
            ME.has(Zone::Hand, names::ISLAND, 1),
            Action::AdvanceTo {
                turn: 2,
                step: TurnStep::PrecombatMain,
            },
            THEM.casts(ANGEL),
            THEM.tapped(names::ISLAND, 2),
            Resolve,
            THEM.controls(ANGEL, 1),
            THEM.has(Zone::Exile, ANGEL, 0),
        ]),
    Scenario::new("An airbent creature of your own waits in exile and is cast the same turn")
        .battlefield(
            P0,
            &[
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                ANGEL,
            ],
        )
        .hand(P0, &[LESSON])
        .library(P0, &[names::ISLAND; 2])
        .library(P1, &[names::ISLAND; 2])
        .actions(&[
            ME.casts(LESSON),
            Resolve,
            ME.has(Zone::Exile, ANGEL, 1),
            ME.tapped(names::PLAINS, 3),
            ME.casts(ANGEL),
            ME.tapped(names::PLAINS, 5),
            Resolve,
            ME.controls(ANGEL, 1),
        ]),
];

/// A spell is airbent from the stack ([CR 701.65a](https://yawgatog.com/resources/magic-rules/#R70165a)):
/// "Certain spells and abilities instruct a player to airbend one or more permanents and/or
/// spells. To do so, that player exiles those objects." Hexing Squelcher can't be countered, and
/// is exiled all the same. Its owner's last two Islands couldn't pay its {1}{R} again.
pub const SPELLS: &[Scenario] = &[Scenario::new(
    "A creature spell that can't be countered is airbent and cast again for two mana",
)
.interaction(&[SQUELCHER])
.at(2, P1, TurnStep::PrecombatMain)
.battlefield(P0, &[names::PLAINS, names::PLAINS, names::ISLAND])
.hand(P0, &[AANG])
.battlefield(
    P1,
    &[names::MOUNTAIN, names::ISLAND, names::ISLAND, names::ISLAND],
)
.hand(P1, &[SQUELCHER])
.actions(&[
    THEM.casts(SQUELCHER),
    ME.casts(AANG),
    Resolve,
    // The only creature or spell there is, so its caster only says that there is a target.
    ME.target_count(1),
    Resolve,
    THEM.controls(SQUELCHER, 0),
    THEM.has(Zone::Exile, SQUELCHER, 1),
    THEM.casts(SQUELCHER),
    THEM.tapped(names::ISLAND, 3),
    Resolve,
    THEM.controls(SQUELCHER, 1),
])];

/// Several permanents are airbent by one instruction, and each may be cast for {2}
/// ([CR 701.65a](https://yawgatog.com/resources/magic-rules/#R70165a)): "For each card exiled
/// this way, for as long as it remains exiled, its owner may cast it". Casting them from exile
/// makes Appa's Allies.
pub const SEVERAL: &[Scenario] =
    &[
        Scenario::new("Two creatures airbent together are each cast from exile for two mana")
            .interaction(&[ANGEL, ELEMENTAL])
            .battlefield(
                P0,
                &[
                    ANGEL,
                    ELEMENTAL,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                ],
            )
            .hand(P0, &[APPA])
            .library(P0, &[names::ISLAND; 2])
            .library(P1, &[names::ISLAND; 2])
            .actions(&[
                ME.casts(APPA),
                Resolve,
                ME.target_count(2),
                // The other of the two is the only one left.
                ME.targets(ANGEL),
                Resolve,
                ME.has(Zone::Exile, ANGEL, 1),
                ME.has(Zone::Exile, ELEMENTAL, 1),
                Action::AdvanceTo {
                    turn: 3,
                    step: TurnStep::PrecombatMain,
                },
                ME.casts(ANGEL),
                ME.tapped(names::PLAINS, 2),
                Resolve,
                Resolve,
                ME.casts(ELEMENTAL),
                ME.tapped(names::PLAINS, 4),
                Resolve,
                Resolve,
                ME.controls(ANGEL, 1),
                ME.controls(ELEMENTAL, 1),
                ME.controls("Ally Token", 2),
            ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(LESSON, SCENARIOS), (AANG, SPELLS), (APPA, SEVERAL)];
