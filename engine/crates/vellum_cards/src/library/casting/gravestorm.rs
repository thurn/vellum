//! Gravestorm ([CR 702.69](https://yawgatog.com/resources/magic-rules/#R70269)).

use vellum_engine::Zone;
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, stack};

use crate::{names, props};

const ORDEAL: &str = names::BITTER_ORDEAL;
const BOLT: &str = names::LIGHTNING_BOLT;
/// "{T}, Sacrifice this artifact: Exile target player's graveyard."
const CRYPT: &str = names::TORMODS_CRYPT;
const FODDER: &str = names::DRAGON_FODDER;
const NOTE: &str = names::MENTAL_NOTE;
const UNSUMMON: &str = names::UNSUMMON;
const GOBLIN: &str = "Goblin Token";
const BEARS: &str = props::GREEN_CREATURE.card;
const ELK: &str = props::VANILLA.card;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;

/// Gravestorm ([CR 702.69a](https://yawgatog.com/resources/magic-rules/#R70269a)): "copy it for
/// each permanent that was put into a graveyard from the battlefield this turn." It is counted as
/// the ability resolves, for every player, with tokens and without cards from any other zone.
pub const GRAVESTORM: &[Scenario] = &[
    Scenario::new(
        "Gravestorm counts each player's permanents, a token, an artifact and a later death",
    )
    .interaction(&[BOLT, CRYPT, FODDER])
    .battlefield(
        P0,
        &[
            BEARS, CRYPT, SWAMP, SWAMP, SWAMP, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
        ],
    )
    .battlefield(P1, &[ELK])
    .hand(P0, &[ORDEAL, FODDER, BOLT, BOLT, BOLT])
    .library(P0, &[ISLAND, MOUNTAIN])
    .library(P1, &[FOREST, ISLAND, MOUNTAIN, PLAINS, SWAMP])
    .actions(&[
        ME.casts(FODDER),
        Resolve,
        ME.casts(BOLT),
        ME.targets(ELK),
        Resolve,
        ME.casts(BOLT),
        ME.targets(GOBLIN),
        Resolve,
        ME.activates(CRYPT, 0),
        ME.targets_player(THEM),
        Resolve,
        ME.casts(ORDEAL),
        ME.targets_player(ME),
        // The fourth permanent dies with the gravestorm ability on the stack.
        ME.casts(BOLT),
        ME.targets(BEARS),
        Resolve,
        Resolve,
        // Each copy gets a new target, so the order they resolve in makes no difference.
        ME.targets_player(THEM),
        ME.targets_player(THEM),
        ME.targets_player(THEM),
        ME.targets_player(THEM),
        stack(5),
        Resolve,
        ME.picks(ISLAND),
        Resolve,
        ME.picks(SWAMP),
        Resolve,
        ME.picks(PLAINS),
        Resolve,
        ME.picks(FOREST),
        Resolve,
        ME.picks(ISLAND),
        ME.has_cards(Zone::Exile, 1),
        // Four found, and the creature card that the artifact exiled.
        THEM.has_cards(Zone::Exile, 5),
    ]),
    Scenario::new("Gravestorm counts no milled card, resolved spell or returned creature")
        .interaction(&[UNSUMMON, NOTE])
        .battlefield(P0, &[BEARS, SWAMP, SWAMP, SWAMP, ISLAND, ISLAND])
        .hand(P0, &[ORDEAL, UNSUMMON, NOTE])
        .library(P0, &[ISLAND; 4])
        .library(P1, &[SWAMP, FOREST])
        .actions(&[
            ME.casts(NOTE),
            Resolve,
            ME.casts(UNSUMMON),
            Resolve,
            ME.casts(ORDEAL),
            ME.targets_player(THEM),
            Resolve,
            stack(1),
            Resolve,
            ME.picks(SWAMP),
            THEM.has(Zone::Exile, SWAMP, 1),
        ]),
];
