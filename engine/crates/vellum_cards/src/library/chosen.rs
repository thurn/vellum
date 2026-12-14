//! Values a permanent chooses as it enters and the abilities that read them back
//! ([CR 607.2d]): "If an object has an ability printed on it that causes a player to 'choose a
//! [value]' and an ability printed on it that refers to 'the chosen [value],' ... those
//! abilities are linked."
//!
//! [CR 607.2d]: https://yawgatog.com/resources/magic-rules/#R6072d

use vellum_card::CounterKind;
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
