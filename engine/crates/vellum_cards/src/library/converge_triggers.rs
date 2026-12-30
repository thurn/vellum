//! Scenarios for converge cast and enters triggers that retain the colors of mana spent to cast
//! a spell through the stack, departure, and entry ([CR 601.2h], [CR 603.2c], [CR 608.2h]).
//!
//! [CR 601.2h]: https://yawgatog.com/resources/magic-rules/#R6012h
//! [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
//! [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h

use vellum_engine::Zone;
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM};

use crate::names;

const MAGMABLOOD: &str = names::MAGMABLOOD_ARCHAIC;
const SUNDERING: &str = names::SUNDERING_ARCHAIC;
const TRANSCENDENT: &str = names::TRANSCENDENT_ARCHAIC;
const HELIX: &str = names::LIGHTNING_HELIX;
const COUNTERSPELL: &str = names::COUNTERSPELL;
const DIVINATION: &str = names::DIVINATION;
const BEARS: &str = names::GRIZZLY_BEARS;
const THOPTER: &str = names::ORNITHOPTER;

/// `PaidAmount::ColorsSpentOf(Objects::TriggeredOn)` retains the colors spent on a triggering spell
/// even if that spell is countered before the trigger resolves, counts repeated colors once,
/// excludes colorless, and applies to every friendly creature.
const MAGMABLOOD_SCENARIOS: &[Scenario] = &[
    Scenario::new(
        "countered two-color spell still gives every friendly creature +2/+0 from cast trigger",
    )
    .interaction(&[HELIX])
    .battlefield(P0, &[MAGMABLOOD, BEARS, names::MOUNTAIN, names::PLAINS])
    .hand(P0, &[HELIX])
    .battlefield(P1, &[names::ISLAND, names::ISLAND])
    .hand(P1, &[COUNTERSPELL])
    .actions(&[
        ME.casts(HELIX),
        ME.targets_player(THEM),
        THEM.casts(COUNTERSPELL),
        Resolve,
        ME.has(Zone::Graveyard, HELIX, 1),
        ME.pt(MAGMABLOOD, 4, 2),
        ME.pt(BEARS, 4, 2),
    ]),
    Scenario::new("two Magmablood Archaics both read a countered two-color spell for +4/+0 total")
        .interaction(&[HELIX])
        .battlefield(
            P0,
            &[
                MAGMABLOOD,
                MAGMABLOOD,
                BEARS,
                names::MOUNTAIN,
                names::PLAINS,
            ],
        )
        .hand(P0, &[HELIX])
        .battlefield(P1, &[names::ISLAND, names::ISLAND])
        .hand(P1, &[COUNTERSPELL])
        .actions(&[
            ME.casts(HELIX),
            ME.targets_player(THEM),
            THEM.casts(COUNTERSPELL),
            Resolve,
            Resolve,
            ME.pt(BEARS, 6, 2),
        ]),
    Scenario::new("repeated colors and colorless mana count only distinct colors for cast trigger")
        .interaction(&[DIVINATION])
        .battlefield(
            P0,
            &[
                MAGMABLOOD,
                BEARS,
                names::ISLAND,
                names::ISLAND,
                names::WASTES,
            ],
        )
        .hand(P0, &[DIVINATION])
        .library(P0, &[names::FOREST, names::FOREST])
        .actions(&[
            ME.casts(DIVINATION),
            Resolve,
            ME.pt(MAGMABLOOD, 3, 2),
            ME.pt(BEARS, 3, 2),
            Resolve,
        ]),
];

/// `Sundering Archaic` bounds its exile target by `PaidAmount::ColorsSpent` (0 colors hits MV 0,
/// 2 colors hits MV 2) and puts a graveyard card on the bottom of its owner's library.
const SUNDERING_SCENARIOS: &[Scenario] = &[
    Scenario::new("two colors spent exiles an opponent's mana value 2 permanent")
        .battlefield(
            P0,
            &[
                names::ISLAND,
                names::MOUNTAIN,
                names::WASTES,
                names::WASTES,
                names::WASTES,
                names::WASTES,
            ],
        )
        .hand(P0, &[SUNDERING])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(SUNDERING),
            Resolve,
            Resolve,
            THEM.has(Zone::Exile, BEARS, 1),
        ]),
    Scenario::new("zero colors spent still exiles a mana value 0 permanent and ignores MV 2")
        .battlefield(P0, &[names::WASTES; 6])
        .hand(P0, &[SUNDERING])
        .battlefield(P1, &[THOPTER, BEARS])
        .actions(&[
            ME.casts(SUNDERING),
            Resolve,
            Resolve,
            THEM.has(Zone::Exile, THOPTER, 1),
            THEM.controls(BEARS, 1),
        ]),
    Scenario::new("activated ability puts a graveyard card on the bottom of its owner's library")
        .battlefield(P0, &[SUNDERING, names::WASTES, names::WASTES])
        .graveyard(P1, &[BEARS])
        .actions(&[
            ME.activates(SUNDERING, 1),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 0),
            THEM.has(Zone::Library, BEARS, 1),
        ]),
];

/// `Transcendent Archaic` draws X cards for colors spent and discards two only when cards are
/// actually drawn (accepting draws and discards; declining or 0 colors skips the discard).
const TRANSCENDENT_SCENARIOS: &[Scenario] = &[
    Scenario::new("accepting optional draw with two colors spent draws two and discards two")
        .battlefield(
            P0,
            &[
                names::ISLAND,
                names::MOUNTAIN,
                names::WASTES,
                names::WASTES,
                names::WASTES,
                names::WASTES,
                names::WASTES,
            ],
        )
        .hand(P0, &[TRANSCENDENT])
        .library(P0, &[names::ISLAND, names::ISLAND])
        .actions(&[
            ME.casts(TRANSCENDENT),
            Resolve,
            Resolve,
            ME.yes(),
            ME.has(Zone::Hand, names::ISLAND, 0),
            ME.has(Zone::Graveyard, names::ISLAND, 2),
        ]),
    Scenario::new("declining optional draw skips the discard")
        .battlefield(
            P0,
            &[
                names::ISLAND,
                names::MOUNTAIN,
                names::WASTES,
                names::WASTES,
                names::WASTES,
                names::WASTES,
                names::WASTES,
            ],
        )
        .hand(P0, &[TRANSCENDENT, names::FOREST])
        .library(P0, &[names::ISLAND, names::ISLAND])
        .actions(&[
            ME.casts(TRANSCENDENT),
            Resolve,
            Resolve,
            ME.no(),
            ME.has(Zone::Hand, names::FOREST, 1),
            ME.has(Zone::Graveyard, names::FOREST, 0),
        ]),
    Scenario::new("zero colors spent draws nothing and skips the discard")
        .battlefield(P0, &[names::WASTES; 7])
        .hand(P0, &[TRANSCENDENT, names::FOREST])
        .library(P0, &[names::ISLAND, names::ISLAND])
        .actions(&[
            ME.casts(TRANSCENDENT),
            Resolve,
            Resolve,
            ME.has(Zone::Hand, names::FOREST, 1),
            ME.has(Zone::Graveyard, names::FOREST, 0),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (MAGMABLOOD, MAGMABLOOD_SCENARIOS),
    (SUNDERING, SUNDERING_SCENARIOS),
    (TRANSCENDENT, TRANSCENDENT_SCENARIOS),
];
