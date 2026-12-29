//! Gifts of an Octopus and an extra turn, token replacements on two Class levels, and a
//! trigger on an opponent's sacrificed token, each at a table where only one opponent is meant.

use vellum_card::{Castings, FaceIx, TurnStep};
use vellum_engine::Zone;
use vellum_scenario::{Action, P0, P1, P2, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to};

use crate::{names, props};

const TALENT: &str = names::FISHERS_TALENT;
const APOTHECARY: &str = names::BLOODROOT_APOTHECARY;
const OCTOMANCER: &str = names::OCTOMANCER;
const PERCH: &str = names::PERCH_PROTECTION;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const PLAINS: &str = names::PLAINS;
const EQUIPMENT: &str = props::EQUIPMENT.card;

/// The card cast with its gift promised.
const fn promised(card: &'static str) -> Action {
    Action::Cast {
        player: P0,
        card,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    }
}

/// A Fish that the upkeep trigger would create is a Shark at level 2, and the Shark an Octopus
/// at level 3.
pub const TALENT_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Fisher's Talent at level 3 turns its Fish into an Octopus")
            .battlefield(
                P0,
                &[TALENT, FOREST, FOREST, FOREST, ISLAND, ISLAND, ISLAND],
            )
            .library(P0, &[FOREST, FOREST])
            .library(P1, &[ISLAND, ISLAND])
            .actions(&[
                ME.activates(TALENT, 1),
                Resolve,
                ME.activates(TALENT, 3),
                Resolve,
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.yes(),
                ME.controls("Octopus Token", 1),
                ME.controls("Shark Token", 0),
                ME.controls("Fish Token", 0),
            ]),
    ];

/// Only the opponent who sacrificed the noncreature token, a Treasure spent on a spell, gets the poison counters.
pub const APOTHECARY_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Bloodroot Apothecary poisons only the opponent who sacrificed a Treasure")
            .seats(3)
            .hand(P0, &[APOTHECARY])
            .battlefield(P0, &[FOREST, FOREST, FOREST])
            .hand(P2, &[EQUIPMENT])
            .actions(&[
                ME.casts(APOTHECARY),
                Resolve,
                ME.targets_player(Player(P2)),
                Resolve,
                ME.controls("Treasure Token", 1),
                Player(P2).controls("Treasure Token", 1),
                THEM.controls("Treasure Token", 0),
                advance_to(3, TurnStep::PrecombatMain),
                Player(P2).casts(EQUIPMENT),
                Resolve,
                Player(P2).player_counters(vellum_card::CounterKind::Poison, 2),
                THEM.player_counters(vellum_card::CounterKind::Poison, 0),
                ME.player_counters(vellum_card::CounterKind::Poison, 0),
            ]),
    ];

/// The promised opponent alone gets the Octopus, which Octomancer then copies.
pub const OCTOMANCER_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Octomancer copies the Octopus it gave one of two opponents")
            .seats(3)
            .hand(P0, &[OCTOMANCER])
            .battlefield(P0, &[FOREST, FOREST, FOREST, ISLAND, ISLAND])
            .actions(&[
                promised(OCTOMANCER),
                ME.chooses_player(Player(P2)),
                Resolve,
                Resolve,
                Player(P2).controls("Octopus Token", 1),
                THEM.controls("Octopus Token", 0),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.controls("Octopus Token", 1),
                THEM.controls("Octopus Token", 0),
            ]),
    ];

/// With the gift promised, the new Birds phase out with everything else, the promised
/// opponent takes the next turn, and Perch Protection exiles itself.
pub const PERCH_SCENARIOS: &[Scenario] = &[Scenario::new(
    "Perch Protection promised to one opponent phases out the Birds and gives them a turn",
)
.seats(3)
.hand(P0, &[PERCH])
.battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
.library(P1, &[ISLAND])
.library(P2, &[ISLAND, ISLAND])
.actions(&[
    promised(PERCH),
    ME.chooses_player(Player(P2)),
    Resolve,
    ME.controls("Bird Token", 0),
    ME.controls(PLAINS, 0),
    ME.has(Zone::Exile, PERCH, 1),
    advance_to(2, TurnStep::PrecombatMain),
    Player(P2).has_cards(Zone::Hand, 1),
    THEM.has_cards(Zone::Hand, 0),
])];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (TALENT, TALENT_SCENARIOS),
    (APOTHECARY, APOTHECARY_SCENARIOS),
    (OCTOMANCER, OCTOMANCER_SCENARIOS),
    (PERCH, PERCH_SCENARIOS),
];
