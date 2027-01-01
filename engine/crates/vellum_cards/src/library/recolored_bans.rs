//! A ban on casting spells of a color, while an effect changes the colors of cards outside the
//! battlefield (Painter's Servant, Mycosynth Lattice). A card is judged by the colors it would have
//! as a spell on the stack ([CR 601.2a]), not by those printed on it ([CR 601.3]).
//!
//! [CR 601.2a]: https://yawgatog.com/resources/magic-rules/#R6012a
//! [CR 601.3]: https://yawgatog.com/resources/magic-rules/#R6013

use vellum_card::Colors;
use vellum_scenario::prelude::{ME, P0, P1, Resolve, Scenario, THEM, Zone};

use super::opponent_rules::castable;
use crate::names;

const IONA: &str = names::IONA_SHIELD_OF_EMERIA;
const LLAWAN: &str = names::LLAWAN_CEPHALID_EMPRESS;
const MAZE: &str = names::MANA_MAZE;

const BOLT: &str = names::LIGHTNING_BOLT;
const FANATIC: &str = names::MOGG_FANATIC;
const GOBLIN: &str = names::RAGING_GOBLIN;
const LATTICE: &str = names::MYCOSYNTH_LATTICE;
const ORNITHOPTER: &str = names::ORNITHOPTER;
const PAINTER: &str = names::PAINTERS_SERVANT;

const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;

const IONA_SCENARIOS: &[Scenario] = &[
    Scenario::new("Iona stops a card that Painter's Servant makes the chosen color")
        .interaction(&[PAINTER, BOLT, FANATIC])
        .battlefield(
            P0,
            &[
                PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS,
                PLAINS,
            ],
        )
        .hand(P0, &[IONA, PAINTER, ORNITHOPTER])
        // The Fanatic's ability gives P1 something to do, so that they receive priority.
        .battlefield(P1, &[MOUNTAIN, FANATIC])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.casts(IONA),
            Resolve,
            ME.chooses_color(Colors::BLUE),
            ME.casts(PAINTER),
            Resolve,
            ME.chooses_color(Colors::BLUE),
            // Iona's controller may still cast a blue card.
            castable(ME, Zone::Hand, ORNITHOPTER, true),
            ME.passes(),
            castable(THEM, Zone::Hand, BOLT, false),
        ]),
    Scenario::new("Iona lets through a card that Mycosynth Lattice makes colorless")
        .interaction(&[LATTICE, BOLT])
        .battlefield(
            P0,
            &[
                LATTICE, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS,
            ],
        )
        .hand(P0, &[IONA])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.casts(IONA),
            Resolve,
            ME.chooses_color(Colors::RED),
            castable(THEM, Zone::Hand, BOLT, true),
        ]),
];

const LLAWAN_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Llawan stops a creature card that Painter's Servant makes blue")
            .interaction(&[PAINTER, GOBLIN])
            .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
            .hand(P0, &[PAINTER, GOBLIN, MOUNTAIN])
            .battlefield(P1, &[LLAWAN])
            .actions(&[
                castable(ME, Zone::Hand, GOBLIN, true),
                ME.casts(PAINTER),
                Resolve,
                ME.chooses_color(Colors::BLUE),
                castable(ME, Zone::Hand, GOBLIN, false),
            ]),
    ];

const MAZE_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Mana Maze stops a card that Painter's Servant gives the last spell's color")
            .interaction(&[PAINTER, BOLT])
            .battlefield(P0, &[MAZE, MOUNTAIN, MOUNTAIN, MOUNTAIN])
            .hand(P0, &[PAINTER, BOLT, ORNITHOPTER])
            .actions(&[
                ME.casts(PAINTER),
                Resolve,
                ME.chooses_color(Colors::BLUE),
                castable(ME, Zone::Hand, ORNITHOPTER, true),
                ME.casts(BOLT),
                ME.targets_player(THEM),
                Resolve,
                castable(ME, Zone::Hand, ORNITHOPTER, false),
            ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as that
/// card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (IONA, IONA_SCENARIOS),
    (LLAWAN, LLAWAN_SCENARIOS),
    (MAZE, MAZE_SCENARIOS),
];
