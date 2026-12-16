//! Values a permanent chooses as it enters and the abilities that read them back
//! ([CR 607.2d]): "If an object has an ability printed on it that causes a player to 'choose a
//! [value]' and an ability printed on it that refers to 'the chosen [value],' ... those
//! abilities are linked."
//!
//! [CR 607.2d]: https://yawgatog.com/resources/magic-rules/#R6072d

use vellum_card::{Colors, CounterKind};
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::names;

const DOLL: &str = names::STUFFY_DOLL;
const MOUNTAIN: &str = names::MOUNTAIN;

/// Stuffy Doll chooses the opponent as it enters, and its "{T}: This creature deals 1 damage
/// to itself." makes its trigger deal that 1 damage to the chosen player on its controller's
/// next turn. It is indestructible, so it stays.
pub const CHOSEN_PLAYER: &[Scenario] =
    &[
        Scenario::new("Stuffy Doll chooses the opponent and its tap deals 1 damage to them")
            .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
            .hand(P0, &[DOLL])
            .actions(&[
                ME.casts(DOLL),
                Resolve,
                ME.chooses_player(THEM),
                ME.has(Zone::Battlefield, DOLL, 1),
                advance_to(3, TurnStep::PrecombatMain),
                ME.activates(DOLL, 2),
                Resolve,
                Resolve,
                THEM.life(19),
                ME.life(20),
                ME.has(Zone::Battlefield, DOLL, 1),
            ]),
    ];

const GRUMGULLY: &str = names::GRUMGULLY_THE_GENEROUS;
const RAGING_GOBLIN: &str = names::RAGING_GOBLIN;
const MOTHER: &str = names::MOTHER_OF_RUNES;
const FERTILE: &str = names::FERTILE_IMAGINATION;
const FOREST: &str = names::FOREST;
const PLAINS: &str = names::PLAINS;

/// Grumgully, the Generous gives each other non-Human creature its controller casts an
/// additional +1/+1 counter as it enters: a Goblin gets one, and a Human none.
pub const OTHERS_ENTER_WITH_COUNTERS: &[Scenario] =
    &[
        Scenario::new("Grumgully gives an entering Goblin a +1/+1 counter and a Human none")
            .interaction(&[MOTHER])
            .battlefield(P0, &[GRUMGULLY, MOUNTAIN, PLAINS])
            .hand(P0, &[RAGING_GOBLIN, MOTHER])
            .actions(&[
                ME.casts(RAGING_GOBLIN),
                Resolve,
                ME.counters(RAGING_GOBLIN, CounterKind::PlusOne, 1),
                ME.pt(RAGING_GOBLIN, 2, 2),
                ME.casts(MOTHER),
                Resolve,
                ME.counters(MOTHER, CounterKind::PlusOne, 0),
                ME.counters(GRUMGULLY, CounterKind::PlusOne, 0),
            ]),
    ];

/// Fertile Imagination choosing creature against a hand of two creatures and a land creates
/// two Saprolings for each creature card revealed: four.
pub const CHOSEN_CARD_TYPE: &[Scenario] =
    &[
        Scenario::new("Fertile Imagination naming creature makes two Saprolings per creature card")
            .interaction(&[MOTHER])
            .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST])
            .hand(P0, &[FERTILE])
            .hand(P1, &[RAGING_GOBLIN, MOTHER, PLAINS])
            .actions(&[
                ME.casts(FERTILE),
                Resolve,
                ME.chooses_named("Creature"),
                ME.controls("Saproling Token", 4),
                THEM.has(Zone::Hand, PLAINS, 1),
                ME.has(Zone::Graveyard, FERTILE, 1),
            ]),
    ];

const AUTOMATON: &str = names::ADAPTIVE_AUTOMATON;
const MIRAGE: &str = names::CONVINCING_MIRAGE;
const BANNER: &str = names::HERALDIC_BANNER;
const ISLAND: &str = names::ISLAND;
const VOLCANIC: &str = names::VOLCANIC_ISLAND;
const BOLT: &str = names::LIGHTNING_BOLT;

/// Adaptive Automaton chooses Goblin, becomes a Goblin itself without buffing itself, and
/// gives another Goblin you control +1/+1 while leaving a non-Goblin unchanged.
pub const CHOSEN_CREATURE_TYPE: &[Scenario] =
    &[
        Scenario::new("Adaptive Automaton becomes the chosen type and buffs other creatures of it")
            .interaction(&[RAGING_GOBLIN, MOTHER])
            .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, RAGING_GOBLIN, MOTHER])
            .hand(P0, &[AUTOMATON])
            .actions(&[
                ME.casts(AUTOMATON),
                Resolve,
                ME.chooses_named("Goblin"),
                ME.pt(AUTOMATON, 2, 2),
                ME.pt(RAGING_GOBLIN, 2, 2),
                ME.pt(MOTHER, 1, 1),
            ]),
    ];

/// Convincing Mirage enchants Volcanic Island and chooses Plains, turning it into a Plains
/// that taps for {W} to cast Mother of Runes.
pub const CHOSEN_BASIC_LAND_TYPE: &[Scenario] =
    &[
        Scenario::new("Convincing Mirage turns Volcanic Island into a Plains that taps for white")
            .interaction(&[VOLCANIC, MOTHER])
            .battlefield(P0, &[ISLAND, ISLAND, VOLCANIC])
            .hand(P0, &[MIRAGE, MOTHER])
            .actions(&[
                ME.casts(MIRAGE),
                ME.targets(VOLCANIC),
                Resolve,
                ME.chooses_named("Plains"),
                ME.casts(MOTHER),
                Resolve,
                ME.controls(MOTHER, 1),
            ]),
    ];

/// Heraldic Banner chooses red, buffs red creatures you control by +1/+0, and taps for {R}
/// to cast Lightning Bolt.
pub const CHOSEN_COLOR_MANA: &[Scenario] =
    &[
        Scenario::new(
            "Heraldic Banner buffs creatures of the chosen color and taps for that color",
        )
        .interaction(&[RAGING_GOBLIN, MOTHER, BOLT])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, RAGING_GOBLIN, MOTHER])
        .hand(P0, &[BANNER, BOLT])
        .actions(&[
            ME.casts(BANNER),
            Resolve,
            ME.chooses_color(Colors::RED),
            ME.pt(RAGING_GOBLIN, 2, 1),
            ME.pt(MOTHER, 1, 1),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
        ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (names::STUFFY_DOLL, CHOSEN_PLAYER),
    (names::GRUMGULLY_THE_GENEROUS, OTHERS_ENTER_WITH_COUNTERS),
    (names::FERTILE_IMAGINATION, CHOSEN_CARD_TYPE),
    (names::ADAPTIVE_AUTOMATON, CHOSEN_CREATURE_TYPE),
    (names::CONVINCING_MIRAGE, CHOSEN_BASIC_LAND_TYPE),
    (names::HERALDIC_BANNER, CHOSEN_COLOR_MANA),
];
