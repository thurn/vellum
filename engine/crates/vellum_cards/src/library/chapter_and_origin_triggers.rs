//! A Saga's final chapter ability triggering, and permanents and spells that come from somewhere
//! other than a player's hand.

use vellum_card::{Castings, FaceIx};
use vellum_engine::TurnStep;
use vellum_engine::state::CounterKind;
use vellum_scenario::{Action, P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::{names, props};

const BOON: &str = names::HISTORIANS_BOON;
const IMPERIUM: &str = names::BIRTH_OF_THE_IMPERIUM;
const DAMNED: &str = names::THE_LOST_AND_THE_DAMNED;
const WAR: &str = names::THE_FIRST_TYRANNIC_WAR;
const UNCLEAN: &str = names::GREAT_UNCLEAN_ONE;
const STIFLE: &str = names::STIFLE;
const CRUCIBLE: &str = names::CRUCIBLE_OF_WORLDS;
const THINK_TWICE: &str = names::THINK_TWICE;
const BALLISTA: &str = names::WALKING_BALLISTA;
const ISLAND: &str = names::ISLAND;
const FOREST: &str = names::FOREST;
const CLONE: &str = names::CLONE;
const CREATURE: &str = props::VANILLA.card;
const ANGEL: &str = "Angel Token";
const SPAWN: &str = "Spawn Token";
const PLAGUEBEARER: &str = "Plaguebearer of Nurgle";

/// "Whenever the final chapter ability of a Saga you control triggers".
const FINAL_CHAPTER: &[Scenario] = &[
    Scenario::new("A countered final chapter still made an Angel")
        .interaction(&[IMPERIUM, STIFLE])
        .battlefield(P0, &[BOON, ISLAND])
        .permanents(
            P0,
            &[Permanent::new(IMPERIUM).counters(CounterKind::Lore, 2)],
        )
        .hand(P0, &[STIFLE])
        .library(P0, &[ISLAND; 3])
        .library(P1, &[ISLAND; 3])
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts(STIFLE),
            ME.targets(IMPERIUM),
            Resolve,
            Resolve,
            ME.controls(ANGEL, 1),
        ]),
    Scenario::new("An earlier chapter makes no Angel")
        .interaction(&[IMPERIUM])
        .battlefield(P0, &[BOON])
        .permanents(
            P0,
            &[Permanent::new(IMPERIUM).counters(CounterKind::Lore, 1)],
        )
        .library(P0, &[ISLAND; 3])
        .library(P1, &[ISLAND; 3])
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            ME.controls(ANGEL, 0),
        ]),
];

/// "From anywhere other than your hand", for a land entering and for a spell.
const OUTSIDE_HAND: &[Scenario] = &[
    Scenario::new("A land played from a graveyard makes a Spawn")
        .interaction(&[CRUCIBLE])
        .battlefield(P0, &[DAMNED, CRUCIBLE])
        .graveyard(P0, &[ISLAND])
        .library(P0, &[ISLAND; 3])
        .library(P1, &[ISLAND; 3])
        .actions(&[ME.plays(ISLAND), Resolve, ME.controls(SPAWN, 1)]),
    Scenario::new("A land played from hand makes no Spawn")
        .battlefield(P0, &[DAMNED])
        .hand(P0, &[ISLAND])
        .library(P0, &[ISLAND; 3])
        .library(P1, &[ISLAND; 3])
        .actions(&[ME.plays(ISLAND), ME.controls(SPAWN, 0)]),
    Scenario::new("A spell cast with flashback makes a Spawn")
        .interaction(&[THINK_TWICE])
        .battlefield(P0, &[DAMNED, ISLAND, ISLAND, ISLAND])
        .graveyard(P0, &[THINK_TWICE])
        .library(P0, &[ISLAND; 3])
        .library(P1, &[ISLAND; 3])
        .actions(&[
            Action::Cast {
                player: P0,
                card: THINK_TWICE,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            Resolve,
            Resolve,
            ME.controls(SPAWN, 1),
        ]),
    Scenario::new("A spell cast from hand makes no Spawn")
        .interaction(&[THINK_TWICE])
        .battlefield(P0, &[DAMNED, ISLAND, ISLAND])
        .hand(P0, &[THINK_TWICE])
        .library(P0, &[ISLAND; 3])
        .library(P1, &[ISLAND; 3])
        .actions(&[ME.casts(THINK_TWICE), Resolve, ME.controls(SPAWN, 0)]),
];

/// "If its mana cost contains {X}, it enters with a number of +1/+1 counters on it equal to the
/// number of lands you control."
const COST_WITH_X: &[Scenario] = &[
    Scenario::new("A creature with X in its cost gets a counter for each land")
        .interaction(&[BALLISTA])
        .battlefield(P0, &[FOREST, FOREST, FOREST])
        .permanents(P0, &[Permanent::new(WAR)])
        .hand(P0, &[BALLISTA])
        .library(P0, &[ISLAND; 3])
        .library(P1, &[ISLAND; 3])
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            ME.picks_up_to(BALLISTA),
            ME.counters(BALLISTA, CounterKind::PlusOne, 3),
        ]),
    Scenario::new("A creature without X in its cost gets no counters")
        .battlefield(P0, &[FOREST, FOREST, FOREST])
        .permanents(P0, &[Permanent::new(WAR)])
        .hand(P0, &[CREATURE])
        .library(P0, &[ISLAND; 3])
        .library(P1, &[ISLAND; 3])
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            ME.picks_up_to(CREATURE),
            ME.counters(CREATURE, CounterKind::PlusOne, 0),
        ]),
    Scenario::new("A Clone copying a creature with X gets a counter for each land")
        .interaction(&[CLONE, BALLISTA])
        .battlefield(P0, &[FOREST, FOREST, FOREST])
        .permanents(P0, &[Permanent::new(WAR)])
        .permanents(
            P1,
            &[Permanent::new(BALLISTA).counters(CounterKind::PlusOne, 1)],
        )
        .hand(P0, &[CLONE])
        .library(P0, &[ISLAND; 3])
        .library(P1, &[ISLAND; 3])
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.done_attacking(),
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            ME.picks_up_to(CLONE),
            ME.picks_up_to(BALLISTA),
            ME.counters(BALLISTA, CounterKind::PlusOne, 3),
        ]),
    Scenario::new("A Clone copying a creature without X gets no counters")
        .interaction(&[CLONE])
        .battlefield(P0, &[FOREST, FOREST, FOREST])
        .permanents(P0, &[Permanent::new(WAR)])
        .permanents(P1, &[Permanent::new(CREATURE)])
        .hand(P0, &[CLONE])
        .library(P0, &[ISLAND; 3])
        .library(P1, &[ISLAND; 3])
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.done_attacking(),
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            ME.picks_up_to(CLONE),
            ME.picks_up_to(CREATURE),
            ME.counters(CREATURE, CounterKind::PlusOne, 0),
        ]),
];

/// "For each opponent who has less life than you", counted after they lose the life.
const LESS_LIFE: &[Scenario] = &[
    Scenario::new("An opponent below you after losing life brings a Plaguebearer")
        .permanents(P0, &[Permanent::new(UNCLEAN).tapped()])
        .life(P1, 21)
        .library(P0, &[ISLAND; 3])
        .library(P1, &[ISLAND; 3])
        .actions(&[
            advance_to(1, TurnStep::End),
            Resolve,
            THEM.life(19),
            ME.controls(PLAGUEBEARER, 1),
        ]),
    Scenario::new("An opponent level with you after losing life brings nothing")
        .permanents(P0, &[Permanent::new(UNCLEAN).tapped()])
        .life(P1, 22)
        .library(P0, &[ISLAND; 3])
        .library(P1, &[ISLAND; 3])
        .actions(&[
            advance_to(1, TurnStep::End),
            Resolve,
            THEM.life(20),
            ME.controls(PLAGUEBEARER, 0),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (BOON, FINAL_CHAPTER),
    (DAMNED, OUTSIDE_HAND),
    (WAR, COST_WITH_X),
    (UNCLEAN, LESS_LIFE),
];
