//! Targets in two zones, from one graveyard and one for each opponent, a filtered target that
//! may be an ability or a spell, a search of library and/or graveyard, and a revealed pile
//! taken from in turns.

use vellum_engine::TurnStep;
use vellum_engine::decision::DecisionKind;
use vellum_engine::state::{CounterKind, Zone};
use vellum_scenario::{P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, stack};

use crate::names;

const SCHEMES: &str = names::SORCERESSS_SCHEMES;
const SACRIFICE: &str = names::LOUISOIXS_SACRIFICE;
const FORAYER: &str = names::QUTRUB_FORAYER;
const OMEGA: &str = names::OMEGA_HEARTLESS_EVOLUTION;
const MOOGLE: &str = names::DELIVERY_MOOGLE;
const MEMORIES: &str = names::MEMORIES_RETURNING;

const MOUNTAIN: &str = names::MOUNTAIN;
const ISLAND: &str = names::ISLAND;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;
const FOREST: &str = names::FOREST;
const MAZE: &str = names::HEDGE_MAZE;
const BOLT: &str = names::LIGHTNING_BOLT;
const BEAR: &str = names::GRIZZLY_BEARS;
const INSPIRATION: &str = names::AURONS_INSPIRATION;
const TOME: &str = names::JAYEMDAE_TOME;
const RING: &str = names::MILLIKIN;
const MOX: &str = names::MOX_OPAL;
const COUNTERSPELL: &str = names::COUNTERSPELL;

/// Sorceress's Schemes returns an exiled card with flashback, or an instant in the graveyard,
/// and its {R} then pays for the Lightning Bolt it returned.
pub const SCHEMES_SCENARIOS: &[Scenario] = &[
    Scenario::new("Sorceress's Schemes returns an exiled card with flashback you own")
        .interaction(&[INSPIRATION, BOLT])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[SCHEMES])
        .exile(P0, &[INSPIRATION])
        .graveyard(P0, &[BOLT])
        .actions(&[
            ME.casts(SCHEMES),
            ME.targets(INSPIRATION),
            Resolve,
            ME.has(Zone::Hand, INSPIRATION, 1),
        ]),
    Scenario::new("Sorceress's Schemes returns Lightning Bolt and pays for it")
        .interaction(&[BOLT])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[SCHEMES])
        .graveyard(P0, &[BOLT])
        .actions(&[
            ME.casts(SCHEMES),
            Resolve,
            ME.has(Zone::Hand, BOLT, 1),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
        ]),
];

/// Louisoix's Sacrifice counters an activated ability, or a noncreature spell.
pub const SACRIFICE_SCENARIOS: &[Scenario] = &[
    Scenario::new("Louisoix's Sacrifice counters Jayemdae Tome's ability")
        .interaction(&[TOME])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND])
        .hand(P0, &[SACRIFICE])
        .battlefield(P1, &[TOME, ISLAND, ISLAND, ISLAND, ISLAND])
        .library(P1, &[PLAINS])
        .actions(&[
            THEM.activates(TOME, 0),
            ME.casts(SACRIFICE),
            stack(0),
            THEM.has_cards(Zone::Hand, 0),
        ]),
    Scenario::new("Louisoix's Sacrifice counters a noncreature spell")
        .interaction(&[BOLT])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND])
        .hand(P0, &[SACRIFICE])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            ME.casts(SACRIFICE),
            stack(0),
            ME.life(20),
            THEM.has(Zone::Graveyard, BOLT, 1),
        ]),
];

/// Qutrub Forayer exiles two cards of one graveyard, although each player's has cards.
pub const FORAYER_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Qutrub Forayer exiles two cards from a single graveyard")
            .interaction(&[BOLT, RING])
            .battlefield(P0, &[SWAMP, SWAMP, SWAMP])
            .hand(P0, &[FORAYER])
            .graveyard(P0, &[BOLT])
            .graveyard(P1, &[COUNTERSPELL, RING])
            .actions(&[
                ME.casts(FORAYER),
                Resolve,
                ME.target_count(2),
                ME.targets(COUNTERSPELL),
                Resolve,
                THEM.has(Zone::Exile, COUNTERSPELL, 1),
                THEM.has(Zone::Exile, RING, 1),
                ME.has(Zone::Graveyard, BOLT, 1),
            ]),
    ];

/// Omega taps one of the opponent's nonland permanents, one that was tapped already too, and
/// counts two nonbasic lands.
pub const OMEGA_SCENARIOS: &[Scenario] = &[Scenario::new(
    "Omega puts stun counters on a tapped creature and gains life for nonbasic lands",
)
.interaction(&[MAZE])
.battlefield(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST, MAZE, MAZE])
.hand(P0, &[OMEGA])
.permanents(P1, &[Permanent::new(BEAR).tapped()])
.actions(&[
    ME.casts(OMEGA),
    Resolve,
    ME.target_count(1),
    Resolve,
    THEM.counters(BEAR, CounterKind::Stun, 2),
    ME.life(22),
])];

/// Delivery Moogle searches the graveyard alone, or both zones at once.
pub const MOOGLE_SCENARIOS: &[Scenario] = &[
    Scenario::new("Delivery Moogle finds Millikin in the graveyard")
        .interaction(&[RING, MOX])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS])
        .hand(P0, &[MOOGLE])
        .graveyard(P0, &[RING, MOX])
        .library(P0, &[ISLAND])
        .actions(&[
            ME.casts(MOOGLE),
            Resolve,
            Resolve,
            ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
            ME.picks_up_to(RING),
            ME.has(Zone::Hand, RING, 1),
        ]),
    Scenario::new("Delivery Moogle searches library and graveyard together")
        .interaction(&[RING])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS])
        .hand(P0, &[MOOGLE])
        .library(P0, &[ISLAND, RING])
        .actions(&[
            ME.casts(MOOGLE),
            Resolve,
            Resolve,
            ME.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
            ME.picks_up_to(RING),
            ME.has(Zone::Hand, RING, 1),
        ]),
];

/// Memories Returning: you take Millikin, the opponent bottoms Lightning Bolt, you take
/// Counterspell, the opponent bottoms Jayemdae Tome, and the last card comes to you.
pub const MEMORIES_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Memories Returning takes turns with the opponent over five cards")
            .interaction(&[RING, BOLT, TOME])
            .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
            .hand(P0, &[MEMORIES])
            .library(P0, &[RING, BOLT, COUNTERSPELL, TOME, PLAINS, SWAMP])
            .actions(&[
                ME.casts(MEMORIES),
                Resolve,
                ME.picks(RING),
                THEM.picks(BOLT),
                ME.picks(COUNTERSPELL),
                THEM.picks(TOME),
                ME.has(Zone::Hand, RING, 1),
                ME.has(Zone::Hand, COUNTERSPELL, 1),
                ME.has(Zone::Hand, PLAINS, 1),
                ME.library_top(&[SWAMP, BOLT, TOME]),
            ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (SCHEMES, SCHEMES_SCENARIOS),
    (SACRIFICE, SACRIFICE_SCENARIOS),
    (FORAYER, FORAYER_SCENARIOS),
    (OMEGA, OMEGA_SCENARIOS),
    (MOOGLE, MOOGLE_SCENARIOS),
    (MEMORIES, MEMORIES_SCENARIOS),
];
