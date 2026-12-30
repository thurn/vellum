//! Answers that each player gives openly as an instruction is carried out ([CR 101.4]): "If
//! multiple players would make choices and/or take actions at the same time, the active player
//! ... makes any choices required, then the next player in turn order ... makes any choices
//! required".
//!
//! [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014

use vellum_card::Colors;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Scenario};
use vellum_scenario_types::{Player, Resolve, advance_to};

use crate::names;

const OBLITERATION: &str = names::SELECTIVE_OBLITERATION;
const SPOTLIGHT: &str = names::SEIZE_THE_SPOTLIGHT;
const BEARS: &str = names::GRIZZLY_BEARS;
const DRAKE: &str = names::WIND_DRAKE;
const GIANT: &str = names::HILL_GIANT;
const WOLF: &str = names::WATCHWOLF;
const ORNITHOPTER: &str = names::ORNITHOPTER;
const TREASURE: &str = "Treasure Token";
const FAME: u8 = 0;
const FORTUNE: u8 = 1;

/// "Each player chooses a color. Then exile each permanent unless it's colorless or it's only the
/// color its controller chose."
const KEPT_COLORS: &[Scenario] = &[Scenario::new(
    "Selective Obliteration leaves each of three players the permanents of their own color",
)
.seats(3)
.battlefield(
    P0,
    &[
        names::WASTES,
        names::WASTES,
        names::WASTES,
        names::WASTES,
        names::WASTES,
        BEARS,
        DRAKE,
        ORNITHOPTER,
        WOLF,
    ],
)
.battlefield(P1, &[BEARS, DRAKE])
.battlefield(P2, &[GIANT, BEARS])
.hand(P0, &[OBLITERATION])
.actions(&[
    Player(P0).casts(OBLITERATION),
    Resolve,
    Player(P0).chooses_color(Colors::GREEN),
    Player(P1).chooses_color(Colors::BLUE),
    Player(P2).chooses_color(Colors::WHITE),
    Player(P0).controls(BEARS, 1),
    Player(P0).controls(ORNITHOPTER, 1),
    Player(P0).controls(names::WASTES, 5),
    Player(P0).has(Zone::Exile, DRAKE, 1),
    Player(P0).has(Zone::Exile, WOLF, 1),
    Player(P1).controls(DRAKE, 1),
    Player(P1).has(Zone::Exile, BEARS, 1),
    Player(P2).has(Zone::Exile, GIANT, 1),
    Player(P2).has(Zone::Exile, BEARS, 1),
])];

/// Three players, with `P0` casting Seize the Spotlight.
const fn spotlight(title: &'static str) -> Scenario {
    Scenario::new(title)
        .seats(3)
        .battlefield(P0, &[names::MOUNTAIN; 3])
        .hand(P0, &[SPOTLIGHT])
        .library(P0, &[names::FOREST; 3])
}

/// "Each opponent chooses fame or fortune. For each player who chose fame, gain control of a
/// creature that player controls until end of turn. ... For each player who chose fortune, you
/// draw a card and create a Treasure token."
const SPLIT_ANSWERS: &[Scenario] = &[
    spotlight("Seize the Spotlight takes a creature from one opponent and pays for the other")
        .battlefield(P1, &[BEARS, GIANT])
        .battlefield(P2, &[DRAKE])
        .actions(&[
            Player(P0).casts(SPOTLIGHT),
            Resolve,
            Player(P1).chooses_number(FAME),
            Player(P2).chooses_number(FORTUNE),
            Player(P0).picks(GIANT),
            Player(P0).controls(GIANT, 1),
            Player(P1).controls(BEARS, 1),
            Player(P2).controls(DRAKE, 1),
            Player(P0).controls(TREASURE, 1),
            Player(P0).has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("Seize the Spotlight gives the creature it takes haste")
        .battlefield(P0, &[names::MOUNTAIN; 3])
        .hand(P0, &[SPOTLIGHT])
        .battlefield(P1, &[GIANT])
        .actions(&[
            Player(P0).casts(SPOTLIGHT),
            Resolve,
            Player(P1).chooses_number(FAME),
            advance_to(1, TurnStep::BeginningOfCombat),
            Player(P0).passes(),
            Player(P0).attacks_with(GIANT),
            advance_to(1, TurnStep::PostcombatMain),
            Player(P1).life(17),
        ]),
    spotlight("Seize the Spotlight takes nothing from a famous opponent with no creature")
        .battlefield(P2, &[DRAKE])
        .actions(&[
            Player(P0).casts(SPOTLIGHT),
            Resolve,
            Player(P1).chooses_number(FAME),
            Player(P2).chooses_number(FAME),
            Player(P0).controls(DRAKE, 1),
            Player(P0).has_cards(Zone::Hand, 0),
            Player(P0).controls(TREASURE, 0),
        ]),
    spotlight("Seize the Spotlight draws and creates once for each opponent who chose fortune")
        .actions(&[
            Player(P0).casts(SPOTLIGHT),
            Resolve,
            Player(P1).chooses_number(FORTUNE),
            Player(P2).chooses_number(FORTUNE),
            Player(P0).has_cards(Zone::Hand, 2),
            Player(P0).controls(TREASURE, 2),
        ]),
];

/// This module's scenarios by the card that has the ability ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(OBLITERATION, KEPT_COLORS), (SPOTLIGHT, SPLIT_ANSWERS)];
