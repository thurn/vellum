//! Investigating a number of times ([CR 701.16a](https://yawgatog.com/resources/magic-rules/#R70116a)),
//! targets counted by X on an enters ability, and where the cards an instruction found go.

use vellum_card::{Castings, FaceIx};
use vellum_engine::state::CounterKind;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{Action, ME, Resolve, THEM, advance_to};

use crate::{names, props};

const INTERROGATION: &str = names::OFFICIOUS_INTERROGATION;
const TEYSA: &str = names::TEYSA_OPULENT_OLIGARCH;
const WOJEK: &str = names::WOJEK_INVESTIGATOR;
const MAZE: &str = names::LOST_IN_THE_MAZE;
const CHARM: &str = names::ARCHDRUIDS_CHARM;
const BREAK_OUT: &str = names::BREAK_OUT;
const COVER_UP: &str = names::DEADLY_COVER_UP;
const RELIVE: &str = names::RELIVE_THE_PAST;
const BEARS: &str = names::GRIZZLY_BEARS;
const DJINN: &str = names::MAHAMOTI_DJINN;
const BOLT: &str = names::LIGHTNING_BOLT;
const CLUE: &str = "Clue Token";
const SPIRIT: &str = "Spirit Token";

/// Officious Interrogation counts the creatures of both target players and investigates that
/// many times; its second target adds {W}{U}.
pub const INTERROGATION_SCENARIOS: &[Scenario] = &[Scenario::new(
    "Officious Interrogation investigates once for each creature of its target players",
)
.hand(P0, &[INTERROGATION])
.battlefield(
    P0,
    &[
        names::PLAINS,
        names::PLAINS,
        names::ISLAND,
        names::ISLAND,
        BEARS,
    ],
)
.battlefield(P1, &[BEARS, DJINN])
.actions(&[
    ME.casts(INTERROGATION),
    ME.target_count(2),
    ME.targets_player(ME),
    ME.tapped(names::PLAINS, 2),
    ME.tapped(names::ISLAND, 2),
    Resolve,
    ME.controls(CLUE, 3),
])];

/// Teysa investigates for the opponent who lost life, and a Clue put into a graveyard makes a
/// Spirit.
pub const TEYSA_SCENARIOS: &[Scenario] = &[Scenario::new(
    "Teysa investigates for an opponent who lost life and trades the Clue for a Spirit",
)
.interaction(&[BOLT])
.battlefield(
    P0,
    &[TEYSA, names::MOUNTAIN, names::MOUNTAIN, names::MOUNTAIN],
)
.hand(P0, &[BOLT])
.library(P0, &[names::PLAINS, names::PLAINS])
.library(P1, &[names::PLAINS])
.actions(&[
    ME.casts(BOLT),
    ME.targets_player(THEM),
    Resolve,
    advance_to(1, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.done_attacking(),
    advance_to(1, TurnStep::End),
    Resolve,
    ME.controls(CLUE, 1),
    ME.activates(CLUE, 0),
    Resolve,
    ME.controls(SPIRIT, 1),
    Resolve,
    ME.controls(CLUE, 0),
])];

/// Wojek Investigator investigates when the opponent holds more cards, and not otherwise.
pub const WOJEK_SCENARIOS: &[Scenario] = &[
    Scenario::new("Wojek Investigator investigates for an opponent with more cards")
        .battlefield(P0, &[WOJEK])
        // Both hands are empty on turn 1, so no upkeep before the opponent's draw on turn 2
        // triggers for them.
        .library(P0, &[names::PLAINS, names::PLAINS])
        .library(P1, &[names::PLAINS, names::PLAINS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            ME.controls(CLUE, 1),
        ]),
    Scenario::new("Wojek Investigator does nothing while its controller holds more cards")
        .battlefield(P0, &[WOJEK])
        .hand(P0, &[BEARS, BEARS, BEARS])
        .library(P0, &[names::PLAINS, names::PLAINS])
        .library(P1, &[names::PLAINS, names::PLAINS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            ME.controls(CLUE, 0),
        ]),
];

/// Lost in the Maze with X of 2 taps both targets and stuns only the opponent's creature. With
/// fewer creatures than X, its ability is removed and taps nothing (see CR 603.3d).
pub const MAZE_SCENARIOS: &[Scenario] = &[
    Scenario::new("Lost in the Maze taps X creatures and stuns those of an opponent")
        .hand(P0, &[MAZE])
        .battlefield(
            P0,
            &[
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                BEARS,
            ],
        )
        .battlefield(P1, &[DJINN])
        .actions(&[
            ME.casts(MAZE),
            ME.x(2),
            Resolve,
            ME.targets(DJINN),
            Resolve,
            THEM.tapped(DJINN, 1),
            ME.tapped(BEARS, 1),
            THEM.counters(DJINN, CounterKind::Stun, 1),
            ME.counters(BEARS, CounterKind::Stun, 0),
        ]),
    Scenario::new("Lost in the Maze taps nothing with fewer creatures than X")
        .hand(P0, &[MAZE])
        .battlefield(
            P0,
            &[
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                BEARS,
            ],
        )
        .actions(&[ME.casts(MAZE), ME.x(2), Resolve, ME.tapped(BEARS, 0)]),
];

/// Archdruid's Charm's search puts a land card onto the battlefield tapped and any other card
/// into the hand.
pub const CHARM_SCENARIOS: &[Scenario] = &[
    Scenario::new("Archdruid's Charm puts a found land onto the battlefield tapped")
        .hand(P0, &[CHARM])
        .battlefield(P0, &[names::FOREST, names::FOREST, names::FOREST])
        .library(P0, &[names::PLAINS, BEARS])
        .actions(&[
            ME.casts(CHARM),
            Resolve,
            ME.picks_up_to(names::PLAINS),
            ME.tapped(names::PLAINS, 1),
            ME.has_cards(Zone::Hand, 0),
        ]),
    Scenario::new("Archdruid's Charm puts a found creature card into the hand")
        .hand(P0, &[CHARM])
        .battlefield(P0, &[names::FOREST, names::FOREST, names::FOREST])
        .library(P0, &[names::PLAINS, BEARS])
        .actions(&[
            ME.casts(CHARM),
            Resolve,
            ME.picks_up_to(BEARS),
            ME.has(Zone::Hand, BEARS, 1),
            ME.controls(BEARS, 0),
        ]),
];

/// Break Out puts a cheap revealed creature onto the battlefield with haste, so it attacks at
/// once, and a dearer one into the hand.
pub const BREAK_OUT_SCENARIOS: &[Scenario] = &[
    Scenario::new("Break Out's creature of mana value 2 enters with haste")
        .hand(P0, &[BREAK_OUT])
        .battlefield(P0, &[names::MOUNTAIN, names::FOREST])
        .library(
            P0,
            &[
                BEARS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .actions(&[
            ME.casts(BREAK_OUT),
            Resolve,
            ME.yes(),
            ME.yes(),
            ME.controls(BEARS, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            THEM.life(18),
        ]),
    Scenario::new("Break Out puts a creature of greater mana value into the hand")
        .hand(P0, &[BREAK_OUT])
        .battlefield(P0, &[names::MOUNTAIN, names::FOREST])
        .library(
            P0,
            &[
                DJINN,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .actions(&[
            ME.casts(BREAK_OUT),
            Resolve,
            ME.yes(),
            ME.has(Zone::Hand, DJINN, 1),
            ME.controls(DJINN, 0),
        ]),
];

/// Deadly Cover-Up with evidence collected exiles a card of the opponent's graveyard and its
/// namesakes, and they draw for each one that left their hand.
pub const COVER_UP_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Deadly Cover-Up's opponent draws for each card exiled from their hand")
            .hand(P0, &[COVER_UP])
            .battlefield(
                P0,
                &[
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                ],
            )
            .graveyard(P0, &[DJINN])
            .graveyard(P1, &[BEARS])
            .hand(P1, &[BEARS, BEARS])
            // The opponent draws a Plains on turn 2, so one Bears stays in their library.
            .library(P1, &[names::PLAINS, BEARS, names::PLAINS, names::PLAINS])
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: COVER_UP,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                Resolve,
                ME.picks_up_to(BEARS),
                ME.picks_up_to(BEARS),
                ME.picks_up_to(BEARS),
                THEM.has(Zone::Exile, BEARS, 4),
                // The Plains they held and two cards for the two Bears that left their hand.
                THEM.has_cards(Zone::Hand, 3),
            ]),
    ];

/// Relive the Past returns an artifact and a land card as 5/5 creatures.
pub const RELIVE_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Relive the Past returns an artifact and a land card as 5/5 creatures")
            .hand(P0, &[RELIVE])
            .battlefield(
                P0,
                &[
                    names::FOREST,
                    names::FOREST,
                    names::FOREST,
                    names::FOREST,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                ],
            )
            .graveyard(P0, &[props::ARTIFACT.card, names::MOUNTAIN])
            .actions(&[
                ME.casts(RELIVE),
                ME.target_count(1),
                ME.target_count(1),
                Resolve,
                ME.pt(props::ARTIFACT.card, 5, 5),
                ME.pt(names::MOUNTAIN, 5, 5),
                ME.has_subtype(names::MOUNTAIN, vellum_card::Subtype::Elemental, true),
            ]),
    ];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (INTERROGATION, INTERROGATION_SCENARIOS),
    (TEYSA, TEYSA_SCENARIOS),
    (WOJEK, WOJEK_SCENARIOS),
    (MAZE, MAZE_SCENARIOS),
    (CHARM, CHARM_SCENARIOS),
    (BREAK_OUT, BREAK_OUT_SCENARIOS),
    (COVER_UP, COVER_UP_SCENARIOS),
    (RELIVE, RELIVE_SCENARIOS),
];
