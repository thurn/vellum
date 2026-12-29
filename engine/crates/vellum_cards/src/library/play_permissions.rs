//! Scenarios for play permissions with per-owner expiry ([CR 611.2a]), milled-card play
//! permissions including lands ([CR 701.17c], [CR 701.18b]), zone-change identity ([CR 400.7]),
//! illegal-target fizzling ([CR 608.2b]), and cast-bound any-type mana and graveyard exile
//! replacement ([CR 609.4b], [CR 614.1a]).
//!
//! [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
//! [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b
//! [CR 609.4b]: https://yawgatog.com/resources/magic-rules/#R6094b
//! [CR 611.2a]: https://yawgatog.com/resources/magic-rules/#R6112a
//! [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
//! [CR 701.17c]: https://yawgatog.com/resources/magic-rules/#R70117c
//! [CR 701.18b]: https://yawgatog.com/resources/magic-rules/#R70118b

use vellum_engine::{DecisionKind, Seat, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::{names, props};

const ARK: &str = names::ARK_OF_HUNGER;
const NITA: &str = names::NITA_FORUM_CONCILIATOR;
const SUSPEND: &str = names::SUSPEND_AGGRESSION;
const TABLET: &str = names::TABLET_OF_DISCOVERY;
const ARCHAIC: &str = names::THE_DAWNING_ARCHAIC;

const BEAR: &str = names::GRIZZLY_BEARS;
const BOLT: &str = names::LIGHTNING_BOLT;
const COUNTERSPELL: &str = names::COUNTERSPELL;
const REPRIEVE: &str = names::REPRIEVE;
const MURDER: &str = names::MURDER;
const CONTROL_MAGIC: &str = names::CONTROL_MAGIC;
const ELK: &str = props::VANILLA.card;

const fn castable(player: Seat, zone: Zone, card: &'static str, available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player,
        zone,
        card,
        available,
    })
}

/// Suspend Aggression: independent per-owner expiry, stolen permanent owned by opponent,
/// and illegal-target fizzling leaving the library card untouched.
const SUSPEND_SCENARIOS: &[Scenario] = &[
    Scenario::new(
        "Suspend Aggression gives each owner an independent expiry through the end of their next turn",
    )
    .battlefield(P0, &[names::MOUNTAIN, names::PLAINS, names::PLAINS])
    .battlefield(P1, &[BEAR, names::FOREST, names::FOREST])
    .hand(P0, &[SUSPEND])
    .library(P0, &[names::MOUNTAIN, names::PLAINS, names::PLAINS, names::PLAINS])
    .library(P1, &[names::FOREST, names::FOREST, names::FOREST, names::FOREST])
    .actions(&[
        ME.casts(SUSPEND),
        Resolve,
        THEM.has(Zone::Exile, BEAR, 1),
        ME.has(Zone::Exile, names::MOUNTAIN, 1),
        // Opponent's next turn (turn 2): opponent can play their exiled creature.
        advance_to(2, TurnStep::PrecombatMain),
        THEM.casts(BEAR),
        Resolve,
        THEM.controls(BEAR, 1),
        // Controller's next turn (turn 3): controller's permission survived past opponent's turn
        // and lets them play their exiled land.
        advance_to(3, TurnStep::PrecombatMain),
        ME.plays(names::MOUNTAIN),
        ME.controls(names::MOUNTAIN, 2),
    ]),
    Scenario::new(
        "Suspend Aggression expires opponent's permission after their next turn while controller's lasts through controller's next turn",
    )
    .battlefield(P0, &[names::MOUNTAIN, names::PLAINS, names::FOREST, names::FOREST])
    .battlefield(P1, &[BEAR, names::FOREST, names::FOREST])
    .hand(P0, &[SUSPEND])
    .library(P0, &[BEAR, names::PLAINS, names::PLAINS, names::PLAINS])
    .library(P1, &[names::FOREST, names::FOREST, names::FOREST, names::FOREST])
    .actions(&[
        ME.casts(SUSPEND),
        Resolve,
        // Skip turn 2 without opponent playing their exiled card.
        advance_to(3, TurnStep::PrecombatMain),
        // Turn 3 (P0's next turn): P0 can still cast their exiled card.
        castable(P0, Zone::Exile, BEAR, true),
        ME.casts(BEAR),
        Resolve,
        ME.controls(BEAR, 1),
        // Turn 4 (P1's second turn after resolution): P1's permission has expired.
        advance_to(4, TurnStep::PrecombatMain),
        castable(P1, Zone::Exile, BEAR, false),
    ]),
    Scenario::new(
        "Suspend Aggression fizzles when its only target becomes illegal and does not exile the top card of library",
    )
    .interaction(&[MURDER])
    .battlefield(P0, &[names::MOUNTAIN, names::PLAINS, names::PLAINS])
    .battlefield(P1, &[BEAR, names::SWAMP, names::SWAMP, names::SWAMP])
    .hand(P0, &[SUSPEND])
    .hand(P1, &[MURDER])
    .library(P0, &[names::FOREST])
    .actions(&[
        ME.casts(SUSPEND),
        THEM.casts(MURDER),
        ME.has(Zone::Exile, names::FOREST, 0),
        ME.has(Zone::Library, names::FOREST, 1),
    ]),
    Scenario::new(
        "Suspend Aggression grants permission to a stolen permanent's owner rather than its controller",
    )
    .interaction(&[CONTROL_MAGIC])
    .battlefield(
        P0,
        &[
            names::ISLAND,
            names::ISLAND,
            names::ISLAND,
            names::ISLAND,
            names::MOUNTAIN,
            names::PLAINS,
            names::PLAINS,
        ],
    )
    .battlefield(P1, &[BEAR, names::FOREST, names::FOREST])
    .hand(P0, &[CONTROL_MAGIC, SUSPEND])
    .library(P0, &[names::PLAINS, names::PLAINS, names::PLAINS])
    .library(P1, &[names::FOREST, names::FOREST, names::FOREST])
    .actions(&[
        ME.casts(CONTROL_MAGIC),
        Resolve,
        ME.controls(BEAR, 1),
        ME.casts(SUSPEND),
        ME.targets(BEAR),
        Resolve,
        // P0 cannot cast P1's exiled creature; P1 can on their next turn.
        castable(P0, Zone::Exile, BEAR, false),
        advance_to(2, TurnStep::PrecombatMain),
        castable(P1, Zone::Exile, BEAR, true),
        THEM.casts(BEAR),
        Resolve,
        THEM.controls(BEAR, 1),
    ]),
];

/// Ark of Hunger and Tablet of Discovery: milled land play, empty mill, and zone-change loss.
const MILLED_PLAY_SCENARIOS: &[Scenario] = &[
    Scenario::new(
        "Ark of Hunger lets you play a milled land from your graveyard and triggers on leaving",
    )
    .battlefield(P0, &[ARK])
    .library(P0, &[names::MOUNTAIN])
    .actions(&[
        ME.activates(ARK, 1),
        Resolve,
        ME.has(Zone::Graveyard, names::MOUNTAIN, 1),
        ME.plays(names::MOUNTAIN),
        Resolve,
        ME.controls(names::MOUNTAIN, 1),
        THEM.life(19),
        ME.life(21),
    ]),
    Scenario::new(
        "Ark of Hunger with an empty library grants no permission to existing graveyard cards",
    )
    .battlefield(P0, &[ARK, names::FOREST, names::FOREST])
    .graveyard(P0, &[BEAR])
    .actions(&[
        ME.activates(ARK, 1),
        Resolve,
        castable(P0, Zone::Graveyard, BEAR, false),
    ]),
    Scenario::new("Ark of Hunger milled permission does not survive a second zone change")
        .interaction(&[MURDER])
        .battlefield(
            P0,
            &[
                ARK,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
            ],
        )
        .battlefield(P1, &[names::SWAMP, names::SWAMP, names::SWAMP])
        .hand(P0, &[names::PLAINS])
        .hand(P1, &[MURDER])
        .library(P0, &[BEAR])
        .actions(&[
            ME.activates(ARK, 1),
            Resolve,
            ME.casts(BEAR),
            Resolve,
            Resolve,
            ME.controls(BEAR, 1),
            ME.passes(),
            THEM.casts(MURDER),
            ME.has(Zone::Graveyard, BEAR, 1),
            // Returned to the graveyard as a new object (CR 400.7): permission is gone.
            castable(P0, Zone::Graveyard, BEAR, false),
        ]),
];

const TABLET_SCENARIOS: &[Scenario] = &[Scenario::new(
    "Tablet of Discovery enters, mills a land, and lets you play that land this turn",
)
.battlefield(P0, &[names::MOUNTAIN, names::MOUNTAIN, names::MOUNTAIN])
.hand(P0, &[TABLET])
.library(P0, &[names::FOREST])
.actions(&[
    ME.casts(TABLET),
    Resolve,
    Resolve,
    ME.has(Zone::Graveyard, names::FOREST, 1),
    ME.plays(names::FOREST),
    ME.controls(names::FOREST, 1),
])];

/// Nita, Forum Conciliator: any-type spending, trigger on casting opponent's spell, and
/// graveyard-to-exile replacement even when countered, not following a later recast.
const NITA_SCENARIOS: &[Scenario] = &[
    Scenario::new(
        "Nita exiles an opponent's instant, lets you cast it with any mana, triggers, and exiles it if countered",
    )
    .interaction(&[BOLT])
    .battlefield(P0, &[NITA, ELK, names::PLAINS, names::PLAINS, names::PLAINS])
    .battlefield(P1, &[names::ISLAND, names::ISLAND])
    .hand(P1, &[COUNTERSPELL])
    .graveyard(P1, &[BOLT])
    .actions(&[
        ME.activates(NITA, 1),
        Resolve,
        THEM.has(Zone::Exile, BOLT, 1),
        // Cast opponent's Lightning Bolt using white mana (Plains).
        ME.casts(BOLT),
        ME.targets_player(THEM),
        // Nita's trigger resolves first, putting a +1/+1 counter on Nita.
        Resolve,
        ME.passes(),
        // Opponent counters Lightning Bolt: it is exiled instead of going to opponent's graveyard.
        THEM.casts(COUNTERSPELL),
        THEM.has(Zone::Exile, BOLT, 1),
        THEM.has(Zone::Graveyard, BOLT, 0),
        THEM.life(20),
    ]),
    Scenario::new(
        "Nita's graveyard-to-exile replacement does not follow a bounced spell onto a later recast",
    )
    .interaction(&[BOLT, REPRIEVE])
    .battlefield(P0, &[NITA, ELK, names::PLAINS, names::PLAINS, names::PLAINS])
    .battlefield(P1, &[names::PLAINS, names::PLAINS, names::MOUNTAIN])
    .hand(P1, &[REPRIEVE])
    .graveyard(P1, &[BOLT])
    .library(P1, &[names::PLAINS])
    .actions(&[
        ME.activates(NITA, 1),
        Resolve,
        // P0 casts P1's Lightning Bolt with white mana.
        ME.casts(BOLT),
        ME.targets_player(THEM),
        Resolve,
        ME.passes(),
        // P1 bounces Lightning Bolt to P1's hand with Reprieve.
        THEM.casts(REPRIEVE),
        THEM.has(Zone::Hand, BOLT, 1),
        // Later, P1 recasts Lightning Bolt from hand: it goes to P1's graveyard, not exile.
        THEM.casts(BOLT),
        THEM.targets_player(ME),
        THEM.has(Zone::Graveyard, BOLT, 1),
        THEM.has(Zone::Exile, BOLT, 0),
    ]),
];

/// The Dawning Archaic: cost reduction applies only to its own spell, and attack cast exiles
/// the spell instead of putting it into the graveyard.
const ARCHAIC_SCENARIOS: &[Scenario] = &[Scenario::new(
    "The Dawning Archaic reduces only its own cost and exiles the free graveyard spell on attack",
)
.interaction(&[BOLT])
.battlefield(
    P0,
    &[
        names::FOREST,
        names::FOREST,
        names::FOREST,
        names::FOREST,
        names::FOREST,
        names::FOREST,
        names::FOREST,
        names::FOREST,
    ],
)
.hand(P0, &[ARCHAIC, BEAR])
.graveyard(P0, &[BOLT, BOLT])
.actions(&[
    // 2 instants in graveyard reduce The Dawning Archaic from {10} to {8}, leaving 0 mana.
    ME.casts(ARCHAIC),
    Resolve,
    ME.controls(ARCHAIC, 1),
    advance_to(3, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.attacks_with(ARCHAIC),
    ME.chooses(DecisionKind::CastOffer, BOLT),
    ME.targets_player(THEM),
    THEM.life(10),
    ME.has(Zone::Exile, BOLT, 1),
    ME.has(Zone::Graveyard, BOLT, 1),
])];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (SUSPEND, SUSPEND_SCENARIOS),
    (ARK, MILLED_PLAY_SCENARIOS),
    (TABLET, TABLET_SCENARIOS),
    (NITA, NITA_SCENARIOS),
    (ARCHAIC, ARCHAIC_SCENARIOS),
];
