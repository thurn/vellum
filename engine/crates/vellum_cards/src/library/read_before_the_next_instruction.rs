//! Clauses that read a counter, or an object that has left, before the next instruction: an
//! entry count read from the permanent that gives it, the final chapter of a Saga that has
//! left, a total of counters as it crosses a threshold, and a number of counters actually
//! removed.

use vellum_card::{CounterKind, PlayerDesignation};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use super::multiplayer::POD;
use crate::{names, props};

const NARCI: &str = names::NARCI_FABLE_SINGER;
const BENALIA: &str = names::HISTORY_OF_BENALIA;
const STIFLE: &str = names::STIFLE;
const DISENCHANT: &str = names::DISENCHANT;
const P: &str = names::PLAINS;
const PIG: &str = names::PRIZE_PIG;
const MERCY: &str = names::ANGELS_MERCY;
const THRINAX: &str = names::BLOODSPORE_THRINAX;
const EOMER: &str = names::EOMER_KING_OF_ROHAN;
const OMARTHIS: &str = names::OMARTHIS_GHOSTFIRE_INITIATE;
const BATTLEGROWTH: &str = names::BATTLEGROWTH;
const CHANDRA: &str = names::CHANDRA_LEGACY_OF_FIRE;
const AJANI: &str = names::AJANI_GOLDMANE;
const MURDER: &str = names::MURDER;
const BEAR: &str = props::GREEN_CREATURE.card;
const COLORLESS: &str = props::COLORLESS_CREATURE.card;
const ISLANDS: &[&str] = &[names::ISLAND; 5];

/// History of Benalia with two lore counters, a turn before its final chapter.
const SAGA: Scenario = Scenario::new("saga")
    .at(1, P1, TurnStep::End)
    .battlefield(P0, &[NARCI])
    .permanents(
        P0,
        &[Permanent::new(BENALIA).counters(CounterKind::Lore, 2)],
    )
    .library(P0, ISLANDS)
    .library(P1, ISLANDS);

const NARCI_SCENARIOS: &[Scenario] = &[
    SAGA.titled("Narci drains for the mana value of a Saga that has already been sacrificed")
        .interaction(&[BENALIA])
        .actions(&[
            advance_to(2, TurnStep::PrecombatMain),
            stack(1),
            ME.has(Zone::Battlefield, BENALIA, 1),
            Resolve,
            ME.has(Zone::Graveyard, BENALIA, 1),
            // The final chapter resolved and the Saga was sacrificed: both triggers wait.
            ME.chooses(DecisionKind::TriggerOrder, NARCI),
            stack(2),
            Resolve,
            Resolve,
            stack(0),
            ME.life(23),
            THEM.life(17),
        ]),
    SAGA.titled("Narci gains nothing when the final chapter ability is countered")
        .interaction(&[BENALIA, STIFLE])
        // Narci's controller holds a second Stifle, so they keep priority while the first
        // is on the stack.
        .battlefield(P0, &[NARCI, names::ISLAND])
        .hand(P0, &[STIFLE])
        .battlefield(P1, &[names::ISLAND])
        .hand(P1, &[STIFLE])
        .actions(&[
            advance_to(2, TurnStep::PrecombatMain),
            ME.passes(),
            THEM.casts(STIFLE),
            Resolve,
            // Narci's draw for the sacrifice is all that is left.
            ME.has(Zone::Graveyard, BENALIA, 1),
            THEM.has(Zone::Graveyard, STIFLE, 1),
            stack(1),
            Resolve,
            stack(0),
            ME.life(20),
            THEM.life(20),
        ]),
    SAGA.titled("Narci reads the mana value of a Saga that left before its final chapter resolved")
        .interaction(&[BENALIA, DISENCHANT, MERCY])
        .battlefield(P0, &[NARCI, P, P, P, P, P, P])
        // Angel's Mercy stays in hand, so priority does not pass by itself.
        .hand(P0, &[DISENCHANT, MERCY])
        .actions(&[
            advance_to(2, TurnStep::PrecombatMain),
            ME.casts(DISENCHANT),
            Resolve,
            ME.has(Zone::Graveyard, BENALIA, 1),
            Resolve,
            Resolve,
            stack(0),
            ME.life(23),
            THEM.life(17),
        ]),
];

/// A Prize Pig that has tapped, with Angel's Mercy to gain 7 life at once.
const TAPPED_PIG: Scenario = Scenario::new("pig")
    .permanents(
        P0,
        &[Permanent {
            tapped: true,
            ..Permanent::new(PIG)
        }],
    )
    .battlefield(P0, &[names::PLAINS; 4])
    .hand(P0, &[MERCY]);

const PIG_SCENARIOS: &[Scenario] = &[TAPPED_PIG
    .titled("One life gain of 7 gives Prize Pig its ribbons, removes them and untaps it")
    .interaction(&[MERCY])
    .actions(&[
        ME.casts(MERCY),
        Resolve,
        Resolve,
        ME.counters(PIG, CounterKind::Ribbon, 0),
        ME.tapped(PIG, 0),
        ME.life(27),
    ])];

const THRINAX_SCENARIOS: &[Scenario] = &[Scenario::new(
    "Another creature enters with as many +1/+1 counters as Bloodspore Thrinax has",
)
.permanents(
    P0,
    &[Permanent::new(THRINAX).counters(CounterKind::PlusOne, 2)],
)
.battlefield(P0, &[names::FOREST; 2])
.hand(P0, &[BEAR])
.actions(&[
    ME.casts(BEAR),
    Resolve,
    ME.counters(BEAR, CounterKind::PlusOne, 2),
])];

const fn crowned(player: Player, held: bool) -> vellum_scenario::Action {
    player.designation(PlayerDesignation::Monarch, held)
}

const EOMER_POD: &[Scenario] = &[POD
    .titled("Eomer crowns one opponent and deals damage to the other")
    .interaction(&[
        names::ADELINE_RESPLENDENT_CATHAR,
        names::URZA_LORD_HIGH_ARTIFICER,
        names::REKI_THE_HISTORY_OF_KAMIGAWA,
    ])
    .battlefield(
        P0,
        &[
            names::MOUNTAIN,
            names::MOUNTAIN,
            names::PLAINS,
            names::PLAINS,
            names::PLAINS,
        ],
    )
    .hand(P0, &[EOMER])
    .actions(&[
        ME.casts(EOMER),
        Resolve,
        ME.targets_player(Player(P1)),
        ME.targets_player(Player(P2)),
        Resolve,
        crowned(Player(P1), true),
        crowned(Player(P2), false),
        Player(P2).life(38),
        Player(P1).life(40),
    ])];

const OMARTHIS_SCENARIOS: &[Scenario] = &[
    Scenario::new("Counters on an opponent's colorless creature let Omarthis grow")
        .interaction(&[BATTLEGROWTH])
        .permanents(
            P0,
            &[Permanent::new(OMARTHIS).counters(CounterKind::PlusOne, 1)],
        )
        .battlefield(P0, &[names::FOREST])
        .battlefield(P1, &[COLORLESS])
        .hand(P0, &[BATTLEGROWTH])
        .actions(&[
            ME.casts(BATTLEGROWTH),
            ME.targets(COLORLESS),
            Resolve,
            Resolve,
            ME.yes(),
            ME.counters(OMARTHIS, CounterKind::PlusOne, 2),
        ]),
    Scenario::new("Omarthis manifests one card for each counter of any kind on it")
        .interaction(&[MURDER])
        .permanents(
            P0,
            &[Permanent::new(OMARTHIS).counters(CounterKind::PlusOne, 2)],
        )
        .battlefield(P0, &[names::SWAMP; 3])
        .hand(P0, &[MURDER])
        .library(P0, ISLANDS)
        .actions(&[
            ME.casts(MURDER),
            Resolve,
            Resolve,
            ME.has_cards(Zone::Library, 3),
        ]),
];

const CHANDRA_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Chandra exiles a card for each loyalty counter it removes")
            .interaction(&[AJANI])
            .battlefield(P0, &[CHANDRA, AJANI])
            .library(P0, ISLANDS)
            .actions(&[
                ME.activates(CHANDRA, 2),
                Resolve,
                ME.picks_up_to(CHANDRA),
                ME.picks_up_to(AJANI),
                ME.has_cards(Zone::Library, 3),
                ME.counters(CHANDRA, CounterKind::Loyalty, 2),
                ME.counters(AJANI, CounterKind::Loyalty, 3),
            ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as that
/// card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (NARCI, NARCI_SCENARIOS),
    (PIG, PIG_SCENARIOS),
    (THRINAX, THRINAX_SCENARIOS),
    (EOMER, EOMER_POD),
    (OMARTHIS, OMARTHIS_SCENARIOS),
    (CHANDRA, CHANDRA_SCENARIOS),
];
