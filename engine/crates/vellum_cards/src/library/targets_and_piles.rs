//! Targets in two zones, from one graveyard and one for each opponent, a filtered target that
//! may be an ability or a spell, a search of library and/or graveyard, and a revealed pile
//! taken from in turns.

use vellum_engine::TurnStep;
use vellum_engine::decision::DecisionKind;
use vellum_engine::state::{CounterKind, Zone};
use vellum_scenario::{Action, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::names;

const SCHEMES: &str = names::SORCERESSS_SCHEMES;
const SACRIFICE: &str = names::LOUISOIXS_SACRIFICE;
const FORAYER: &str = names::QUTRUB_FORAYER;
const OMEGA: &str = names::OMEGA_HEARTLESS_EVOLUTION;
const DOMINATE: &str = names::DOMINATE;
const CAMERA: &str = names::PETER_PARKERS_CAMERA;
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
const VAEVICTIS: &str = names::VAEVICTIS_ASMADI_THE_DIRE;
const TREASON: &str = names::ACT_OF_TREASON;
const ALEXIOS: &str = names::ALEXIOS_DEIMOS_OF_KOSMOS;
const WARDEN: &str = names::SOUL_WARDEN;
const GIANT: &str = names::HILL_GIANT;
/// "Create two 1/1 white Soldier creature tokens."
const ALARM: &str = names::RAISE_THE_ALARM;
const SOLDIER: &str = "Soldier Token";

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

/// Qutrub Forayer exiles two cards of one graveyard, although each player's has cards. A copy
/// of its trigger changes its targets one at a time and can move both to the other graveyard.
pub const FORAYER_SCENARIOS: &[Scenario] = &[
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
    Scenario::new("A copy of Qutrub Forayer's trigger takes two cards of another graveyard")
        .interaction(&[BOLT, RING, CAMERA])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP, SWAMP])
        .permanents(P0, &[Permanent::new(CAMERA).counters(CounterKind::Film, 3)])
        .hand(P0, &[FORAYER])
        .graveyard(P0, &[BOLT, BEAR])
        .graveyard(P1, &[COUNTERSPELL, RING])
        .actions(&[
            ME.casts(FORAYER),
            Resolve,
            ME.target_count(2),
            ME.targets(COUNTERSPELL),
            ME.activates(CAMERA, 1),
            Resolve,
            ME.targets(BOLT),
            Resolve,
            ME.has(Zone::Exile, BOLT, 1),
            ME.has(Zone::Exile, BEAR, 1),
            THEM.has(Zone::Graveyard, COUNTERSPELL, 1),
            Resolve,
            THEM.has(Zone::Exile, COUNTERSPELL, 1),
            THEM.has(Zone::Exile, RING, 1),
        ]),
];

/// Omega taps one of the opponent's nonland permanents, one that was tapped already too, and
/// counts two nonbasic lands. With two opponents, a target that moves from one to the other
/// before the ability resolves is no longer controlled by "that opponent" (see CR 608.2b).
pub const OMEGA_SCENARIOS: &[Scenario] = &[
    Scenario::new(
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
    ]),
    Scenario::new("Omega leaves alone a permanent that has moved to another opponent")
        .seats(3)
        .interaction(&[MAZE, DOMINATE, RING])
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST, MAZE, MAZE])
        .hand(P0, &[OMEGA])
        .battlefield(P1, &[BEAR])
        .battlefield(P2, &[RING, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .hand(P2, &[DOMINATE])
        .actions(&[
            ME.casts(OMEGA),
            Resolve,
            ME.target_count(2),
            ME.targets(BEAR),
            Player(P2).casts(DOMINATE),
            Player(P2).targets(BEAR),
            Resolve,
            Player(P2).controls(BEAR, 1),
            Resolve,
            Player(P2).counters(BEAR, CounterKind::Stun, 0),
            Player(P2).counters(RING, CounterKind::Stun, 2),
            ME.life(22),
        ]),
];

/// From the main phase of the first turn to its beginning of combat, before attackers.
const TO_COMBAT: Action = advance_to(1, TurnStep::BeginningOfCombat);

/// Vaevictis Asmadi, the Dire's controller targets exactly one permanent of each player, their
/// own among them, and only a player who sacrificed theirs reveals the top card of their library.
pub const VAEVICTIS_SCENARIOS: &[Scenario] = &[
    Scenario::new("Vaevictis sacrifices one permanent of each player for their top card")
        .interaction(&[GIANT, BOLT])
        .battlefield(P0, &[VAEVICTIS, FOREST])
        .battlefield(P1, &[BEAR, ISLAND])
        .library(P0, &[GIANT])
        .library(P1, &[BOLT])
        .actions(&[
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(VAEVICTIS),
            ME.targets(FOREST),
            ME.targets(BEAR),
            Resolve,
            ME.has(Zone::Graveyard, FOREST, 1),
            ME.controls(GIANT, 1),
            THEM.has(Zone::Graveyard, BEAR, 1),
            THEM.controls(ISLAND, 1),
            // A card that is no permanent card stays on top.
            THEM.library_top(&[BOLT]),
        ]),
    // "If any player controls no permanents, Vaevictis's ability won't have sufficient legal
    // targets, so it's removed from the stack without any effect."
    Scenario::new("Vaevictis's trigger is removed while a player controls no permanent")
        .interaction(&[GIANT])
        .battlefield(P0, &[VAEVICTIS, FOREST])
        .library(P0, &[GIANT])
        .actions(&[
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(VAEVICTIS),
            stack(0),
            ME.controls(FOREST, 1),
            ME.library_top(&[GIANT]),
        ]),
    Scenario::new("Vaevictis takes one permanent of each of three players")
        .seats(3)
        .interaction(&[GIANT])
        .battlefield(P0, &[VAEVICTIS, FOREST])
        .battlefield(P1, &[BEAR])
        .battlefield(P2, &[FOREST, GIANT])
        .library(P0, &[ISLAND])
        .library(P1, &[MOUNTAIN])
        .library(P2, &[SWAMP])
        .actions(&[
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(VAEVICTIS),
            ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P2 }),
            ME.targets(FOREST),
            ME.targets(BEAR),
            ME.targets(GIANT),
            Resolve,
            ME.controls(ISLAND, 1),
            THEM.controls(BEAR, 0),
            THEM.controls(MOUNTAIN, 1),
            Player(P2).controls(GIANT, 0),
            Player(P2).controls(FOREST, 1),
            Player(P2).controls(SWAMP, 1),
        ]),
    Scenario::new("Vaevictis's controller gets a card for a token they sacrificed")
        .interaction(&[GIANT, ALARM])
        .battlefield(P0, &[VAEVICTIS, PLAINS, PLAINS])
        .battlefield(P1, &[FOREST])
        .hand(P0, &[ALARM])
        .library(P0, &[GIANT])
        .library(P1, &[SWAMP])
        .actions(&[
            ME.casts(ALARM),
            Resolve,
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(VAEVICTIS),
            ME.targets(SOLDIER),
            Resolve,
            ME.controls(SOLDIER, 1),
            ME.controls(GIANT, 1),
            THEM.controls(SWAMP, 1),
        ]),
    // The creature is no longer controlled by the player it was chosen for (see CR 608.2b), so nobody
    // sacrifices it, and that player reveals nothing.
    Scenario::new("Vaevictis leaves alone a target that has moved to another player")
        .interaction(&[GIANT, DOMINATE])
        .battlefield(P0, &[VAEVICTIS, BEAR])
        .battlefield(P1, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, FOREST])
        .hand(P1, &[DOMINATE])
        .library(P0, &[GIANT])
        .library(P1, &[SWAMP])
        .actions(&[
            TO_COMBAT,
            ME.passes(),
            THEM.passes(),
            ME.attacks_with(VAEVICTIS),
            ME.done_attacking(),
            ME.targets(BEAR),
            ME.targets(FOREST),
            THEM.casts(DOMINATE),
            THEM.x(2),
            // Nobody can answer the trigger then, so it resolves too.
            Resolve,
            THEM.controls(BEAR, 1),
            ME.library_top(&[GIANT]),
            THEM.has(Zone::Graveyard, FOREST, 1),
            THEM.controls(SWAMP, 1),
        ]),
    // The player who sacrificed it is its controller, though it goes to its owner's graveyard.
    Scenario::new("Vaevictis's controller sacrifices a creature they gained control of")
        .interaction(&[GIANT, TREASON])
        .battlefield(P0, &[VAEVICTIS, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[TREASON])
        .battlefield(P1, &[BEAR, FOREST])
        .library(P0, &[GIANT])
        .library(P1, &[SWAMP])
        .actions(&[
            ME.casts(TREASON),
            ME.targets(BEAR),
            Resolve,
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(VAEVICTIS),
            ME.done_attacking(),
            ME.targets(BEAR),
            Resolve,
            THEM.has(Zone::Graveyard, BEAR, 1),
            ME.controls(GIANT, 1),
            THEM.controls(SWAMP, 1),
        ]),
    Scenario::new("Vaevictis gives nothing for a permanent that can't be sacrificed")
        .interaction(&[GIANT, ALEXIOS])
        .battlefield(P0, &[VAEVICTIS, FOREST])
        .battlefield(P1, &[ALEXIOS])
        .library(P0, &[GIANT])
        .library(P1, &[SWAMP])
        .actions(&[
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(VAEVICTIS),
            ME.targets(FOREST),
            Resolve,
            ME.controls(GIANT, 1),
            THEM.controls(ALEXIOS, 1),
            THEM.library_top(&[SWAMP]),
        ]),
    // Each player acts at once (see CR 101.4), so the opponent's Soul Warden enters together with
    // the active player's creature and sees it.
    Scenario::new("Vaevictis puts every player's card onto the battlefield at once")
        .interaction(&[WARDEN])
        .battlefield(P0, &[VAEVICTIS, FOREST])
        .battlefield(P1, &[ISLAND])
        .library(P0, &[BEAR])
        .library(P1, &[WARDEN])
        .actions(&[
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(VAEVICTIS),
            ME.targets(FOREST),
            Resolve,
            ME.controls(BEAR, 1),
            THEM.controls(WARDEN, 1),
            Resolve,
            THEM.life(21),
        ]),
];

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
    (VAEVICTIS, VAEVICTIS_SCENARIOS),
    (MOOGLE, MOOGLE_SCENARIOS),
    (MEMORIES, MEMORIES_SCENARIOS),
];
