//! Space sculptor: who assigns which creature to a sector, and what the sectors do.

use vellum_card::{CounterKind, DecisionKind};
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use super::multiplayer::{ADELINE, POD, REKI, URZA};
use crate::names;

const BELEREN: &str = names::SPACE_BELEREN;
const BEARS: &str = names::GRIZZLY_BEARS;
const GIANT: &str = names::HILL_GIANT;
const ANGEL: &str = names::SERRA_ANGEL;
const ACT_OF_TREASON: &str = names::ACT_OF_TREASON;
const CLONE: &str = names::CLONE;
const DOWNFALL: &str = names::HEROS_DOWNFALL;
const FODDER: &str = names::DRAGON_FODDER;
const RAISE_THE_ALARM: &str = names::RAISE_THE_ALARM;
const GOBLIN: &str = "Goblin Token";
const SOLDIER: &str = "Soldier Token";
const VAULT: &str = names::MUTAVAULT;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;

const ALPHA: u8 = 0;
const BETA: u8 = 1;
const GAMMA: u8 = 2;

const SECTORS: &[Scenario] = &[
    Scenario::new("A creature can be blocked this turn only by a creature in its sector")
        .battlefield(P0, &[BELEREN, BEARS])
        .battlefield(P1, &[GIANT, ANGEL])
        .actions(&[
            THEM.chooses_number(ALPHA),
            THEM.chooses_number(BETA),
            ME.chooses_number(BETA),
            ME.activates(BELEREN, 0),
            ME.has_loyalty(BELEREN, 4),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            THEM.deciding(DecisionKind::Blocker, 2),
            THEM.chooses(DecisionKind::Blocker, ANGEL),
            advance_to(1, TurnStep::PostcombatMain),
            ME.has(Zone::Graveyard, BEARS, 1),
            THEM.life(20),
        ]),
    Scenario::new("Each creature in the chosen sector gets a counter, whoever controls it")
        .battlefield(P0, &[BELEREN, BEARS])
        .battlefield(P1, &[GIANT, ANGEL])
        .actions(&[
            THEM.chooses_number(GAMMA),
            THEM.chooses_number(BETA),
            ME.chooses_number(GAMMA),
            ME.activates(BELEREN, 1),
            Resolve,
            ME.chooses_number(GAMMA),
            ME.pt(BEARS, 3, 3),
            THEM.pt(GIANT, 4, 4),
            THEM.pt(ANGEL, 4, 4),
        ]),
    Scenario::new("The sectors last until the ability of a planeswalker with no loyalty resolves")
        .permanents(
            P0,
            &[
                Permanent::new(BELEREN).counters(CounterKind::Loyalty, 5),
                Permanent::new(BEARS),
            ],
        )
        .battlefield(P1, &[GIANT, ANGEL])
        .actions(&[
            THEM.chooses_number(ALPHA),
            THEM.chooses_number(BETA),
            ME.chooses_number(BETA),
            ME.activates(BELEREN, 2),
            ME.has(Zone::Graveyard, BELEREN, 1),
            Resolve,
            ME.chooses_number(ALPHA),
            THEM.has(Zone::Graveyard, GIANT, 1),
            THEM.controls(ANGEL, 1),
            ME.controls(BEARS, 1),
        ]),
    Scenario::new("A creature that enters later is assigned to a sector too")
        .battlefield(P0, &[BELEREN, FOREST, FOREST])
        .hand(P0, &[BEARS])
        .battlefield(P1, &[GIANT])
        .actions(&[
            THEM.chooses_number(BETA),
            ME.casts(BEARS),
            Resolve,
            ME.chooses_number(ALPHA),
            ME.activates(BELEREN, 1),
            Resolve,
            ME.chooses_number(ALPHA),
            ME.pt(BEARS, 3, 3),
            THEM.pt(GIANT, 3, 3),
        ]),
    // CR 702.158b: a designation stays with a permanent whoever controls it.
    Scenario::new("A creature keeps its sector as its controller changes")
        .interaction(&[ACT_OF_TREASON])
        .battlefield(P0, &[BELEREN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[ACT_OF_TREASON])
        .battlefield(P1, &[GIANT])
        .actions(&[
            THEM.chooses_number(BETA),
            ME.casts(ACT_OF_TREASON),
            Resolve,
            ME.controls(GIANT, 1),
            ME.activates(BELEREN, 1),
            Resolve,
            ME.chooses_number(BETA),
            ME.pt(GIANT, 4, 4),
        ]),
    // CR 702.158b: a designation is not part of the copiable values.
    Scenario::new("A copy of a creature is assigned to a sector of its own")
        .interaction(&[CLONE])
        .battlefield(P0, &[BELEREN, ISLAND, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[CLONE])
        .battlefield(P1, &[GIANT])
        .actions(&[
            THEM.chooses_number(GAMMA),
            ME.casts(CLONE),
            Resolve,
            ME.picks_up_to(GIANT),
            ME.chooses_number(ALPHA),
            ME.activates(BELEREN, 1),
            Resolve,
            ME.chooses_number(GAMMA),
            THEM.pt(GIANT, 4, 4),
            ME.pt(GIANT, 3, 3),
        ]),
    // The land is no creature between the two turns, and is not asked about again.
    Scenario::new("A land keeps its sector while it is not a creature")
        .interaction(&[VAULT])
        .battlefield(P0, &[BELEREN, VAULT, FOREST])
        .library(P0, &[FOREST, FOREST])
        .library(P1, &[FOREST, FOREST])
        .actions(&[
            ME.activates(VAULT, 1),
            Resolve,
            ME.chooses_number(BETA),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(3, TurnStep::PrecombatMain),
            ME.creature(VAULT, false),
            ME.activates(VAULT, 1),
            Resolve,
            ME.activates(BELEREN, 1),
            Resolve,
            ME.chooses_number(BETA),
            ME.pt(VAULT, 3, 3),
        ]),
    Scenario::new("Tokens that enter together are assigned one at a time")
        .interaction(&[FODDER])
        .permanents(
            P0,
            &[
                Permanent::new(BELEREN).counters(CounterKind::Loyalty, 5),
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
            ],
        )
        .hand(P0, &[FODDER])
        .actions(&[
            ME.casts(FODDER),
            Resolve,
            ME.chooses_number(ALPHA),
            ME.chooses_number(BETA),
            ME.controls(GOBLIN, 2),
            ME.activates(BELEREN, 2),
            Resolve,
            ME.chooses_number(ALPHA),
            ME.controls(GOBLIN, 1),
        ]),
    // Both players control a sculptor, so the active player assigns first (see CR 101.4). An
    // empty sector is chosen for the -5, and the other sculptor keeps the sectors in place.
    Scenario::new("The sectors stay while the other player has a sculptor")
        .permanents(
            P0,
            &[
                Permanent::new(BELEREN).counters(CounterKind::Loyalty, 5),
                Permanent::new(BEARS),
            ],
        )
        .battlefield(P1, &[BELEREN, GIANT])
        .library(P1, &[FOREST, FOREST])
        .actions(&[
            ME.chooses_number(ALPHA),
            THEM.chooses_number(BETA),
            ME.activates(BELEREN, 2),
            Resolve,
            ME.chooses_number(GAMMA),
            ME.has(Zone::Graveyard, BELEREN, 1),
            ME.controls(BEARS, 1),
            THEM.controls(GIANT, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.activates(BELEREN, 1),
            Resolve,
            THEM.chooses_number(BETA),
            THEM.pt(GIANT, 4, 4),
            ME.pt(BEARS, 2, 2),
        ]),
    Scenario::new("Creatures are assigned anew for a sculptor that enters after the last one left")
        .permanents(
            P0,
            &[
                Permanent::new(BELEREN).counters(CounterKind::Loyalty, 5),
                Permanent::new(BEARS),
                Permanent::new(PLAINS),
                Permanent::new(PLAINS),
                Permanent::new(ISLAND),
                Permanent::new(ISLAND),
            ],
        )
        .hand(P0, &[BELEREN])
        .battlefield(P1, &[GIANT])
        .actions(&[
            THEM.chooses_number(ALPHA),
            ME.chooses_number(BETA),
            ME.activates(BELEREN, 2),
            Resolve,
            ME.chooses_number(GAMMA),
            ME.casts(BELEREN),
            Resolve,
            THEM.chooses_number(BETA),
            ME.chooses_number(ALPHA),
            ME.activates(BELEREN, 1),
            Resolve,
            ME.chooses_number(ALPHA),
            ME.pt(BEARS, 3, 3),
            THEM.pt(GIANT, 3, 3),
        ]),
    Scenario::new("Creatures in different sectors block as usual before the first ability is used")
        .battlefield(P0, &[BELEREN, BEARS])
        .battlefield(P1, &[GIANT])
        .actions(&[
            THEM.chooses_number(ALPHA),
            ME.chooses_number(BETA),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            THEM.chooses(DecisionKind::Blocker, GIANT),
            advance_to(1, TurnStep::PostcombatMain),
            ME.has(Zone::Graveyard, BEARS, 1),
            THEM.life(20),
        ]),
    // The restriction is on every creature for the turn, not on those there as it began.
    Scenario::new("A creature that enters after the restriction blocks only within its sector")
        .interaction(&[RAISE_THE_ALARM])
        .battlefield(P0, &[BELEREN, BEARS])
        .battlefield(P1, &[PLAINS, PLAINS])
        .hand(P1, &[RAISE_THE_ALARM])
        .actions(&[
            ME.chooses_number(BETA),
            ME.activates(BELEREN, 0),
            Resolve,
            ME.passes(),
            THEM.casts(RAISE_THE_ALARM),
            THEM.chooses_number(ALPHA),
            THEM.chooses_number(BETA),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            THEM.deciding(DecisionKind::Blocker, 2),
            THEM.chooses(DecisionKind::Blocker, SOLDIER),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.controls(SOLDIER, 1),
            THEM.life(20),
        ]),
    // CR 702.158b: once the ability has resolved nothing has space sculptor, so no creature is in
    // a sector and either one may block.
    Scenario::new("Blocks are free once the only sculptor was destroyed with its ability waiting")
        .interaction(&[DOWNFALL])
        .battlefield(P0, &[BELEREN, BEARS])
        .battlefield(P1, &[GIANT, ANGEL, SWAMP, SWAMP, SWAMP])
        .hand(P1, &[DOWNFALL])
        .actions(&[
            THEM.chooses_number(ALPHA),
            THEM.chooses_number(BETA),
            ME.chooses_number(BETA),
            ME.activates(BELEREN, 0),
            THEM.casts(DOWNFALL),
            THEM.targets(BELEREN),
            Resolve,
            ME.has(Zone::Graveyard, BELEREN, 1),
            stack(0),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            THEM.deciding(DecisionKind::Blocker, 3),
            THEM.chooses(DecisionKind::Blocker, GIANT),
            THEM.chooses(DecisionKind::Blocker, ANGEL),
            advance_to(1, TurnStep::PostcombatMain),
            ME.has(Zone::Graveyard, BEARS, 1),
            THEM.life(20),
        ]),
    // P2 has no sculptor and assigns first. P1, whose turn it is, then assigns before P0.
    POD.titled("Players without a sculptor assign first and the rest follow in turn order")
        .interaction(&[ADELINE, URZA, REKI])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[BELEREN, GIANT])
        .battlefield(P1, &[BELEREN, BEARS])
        .battlefield(P2, &[ANGEL])
        .actions(&[
            Player(P2).chooses_number(GAMMA),
            Player(P1).chooses_number(ALPHA),
            Player(P0).chooses_number(GAMMA),
            Player(P1).activates(BELEREN, 1),
            Resolve,
            Player(P1).chooses_number(GAMMA),
            Player(P1).pt(BEARS, 2, 2),
            Player(P0).pt(GIANT, 4, 4),
            Player(P2).pt(ANGEL, 5, 5),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(BELEREN, SECTORS)];
