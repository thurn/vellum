//! Connive ([CR 701.50](https://yawgatog.com/resources/magic-rules/#R70150)): what a creature gets
//! for it, what it makes trigger ([`vellum_card::Act::Connives`]), and who connives with a creature that
//! has left.

use vellum_engine::state::CounterKind;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::library::multiplayer::POD;
use crate::{names, props};

const SHREDDER: &str = names::LEDGER_SHREDDER;
const BOLT: &str = names::LIGHTNING_BOLT;

/// A conniving creature gets a +1/+1 counter only for a nonland card discarded
/// ([CR 701.50a](https://yawgatog.com/resources/magic-rules/#R70150a)): "that permanent's
/// controller draws a card, then discards a card. If a nonland card is discarded this way,
/// that player puts a +1/+1 counter on the conniving permanent." Ledger Shredder connives for
/// each player's second spell of a turn: the opponent's in their turn, then its controller's
/// in the next.
pub const SCENARIOS: &[Scenario] = &[Scenario::new(
    "Ledger Shredder gets a counter for a nonland card discarded and none for a land",
)
.interaction(&[BOLT])
.at(2, P1, TurnStep::PrecombatMain)
.battlefield(P0, &[SHREDDER, names::MOUNTAIN, names::MOUNTAIN])
.hand(P0, &[BOLT, BOLT, props::VANILLA.card, names::MOUNTAIN])
.library(
    P0,
    &[names::ISLAND, names::ISLAND, names::ISLAND, names::ISLAND],
)
.battlefield(P1, &[names::MOUNTAIN, names::MOUNTAIN])
.hand(P1, &[BOLT, BOLT])
.library(P1, &[names::ISLAND, names::ISLAND])
.actions(&[
    THEM.casts(BOLT),
    THEM.targets_player(ME),
    Resolve,
    THEM.casts(BOLT),
    THEM.targets_player(ME),
    // Ledger Shredder's trigger resolves before the second Lightning Bolt.
    Resolve,
    ME.picks(props::VANILLA.card),
    ME.counters(SHREDDER, CounterKind::PlusOne, 1),
    Resolve,
    ME.life(14),
    advance_to(3, TurnStep::PrecombatMain),
    ME.casts(BOLT),
    ME.targets_player(THEM),
    Resolve,
    ME.casts(BOLT),
    ME.targets_player(THEM),
    Resolve,
    ME.picks(names::ISLAND),
    ME.has(Zone::Graveyard, names::ISLAND, 1),
    ME.counters(SHREDDER, CounterKind::PlusOne, 1),
    Resolve,
    THEM.life(14),
])];

const RAFFINE: &str = names::RAFFINE_SCHEMING_SEER;
const SOLDIER: &str = "Soldier Token";

/// With two attackers the Soldier connives 2
/// ([CR 701.50d](https://yawgatog.com/resources/magic-rules/#R70150d)): "draws N cards,
/// discards N cards, then puts a number of +1/+1 counters on the permanent equal to the
/// number of nonland cards discarded this way." Only the front of the double-faced card
/// counts in the graveyard.
pub const CONNIVE_TWO: &[Scenario] =
    &[
        Scenario::new("Raffine, Scheming Seer has an attacking token connive two")
            .interaction(&[names::RAISE_THE_ALARM, names::BALA_GED_RECOVERY])
            .permanents(P0, &[Permanent::new(RAFFINE), Permanent::token(SOLDIER)])
            .graveyard(P0, &[names::RAISE_THE_ALARM])
            .hand(P0, &[FOREST])
            .library(P0, &[names::BALA_GED_RECOVERY, ISLAND, PLAINS])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(RAFFINE),
                ME.attacks_with(SOLDIER),
                ME.targets(SOLDIER),
                Resolve,
                ME.picks(names::BALA_GED_RECOVERY),
                ME.picks(ISLAND),
                ME.has(Zone::Hand, FOREST, 1),
                ME.has(Zone::Graveyard, names::BALA_GED_RECOVERY, 1),
                ME.has(Zone::Graveyard, ISLAND, 1),
                ME.counters(SOLDIER, CounterKind::PlusOne, 1),
                ME.counters(RAFFINE, CounterKind::PlusOne, 0),
            ]),
    ];

const PURPOSE: &str = names::GLORIOUS_PURPOSE;
const INFORMANT: &str = names::RAFFINES_INFORMANT;
const GIANT: &str = names::HILL_GIANT;
const SHOCK: &str = names::SHOCK;
const ANGER: &str = names::BLIND_WITH_ANGER;
const STRUCKER: &str = names::BARON_STRUCKER_HYDRA_OVERLORD;
const CATS: &str = names::KRAVENS_CATS;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;

/// Player 0 has `watchers` and casts Raffine's Informant, which connives as it enters.
const fn conniving(name: &'static str, watchers: &'static [Permanent]) -> Scenario {
    Scenario::new(name)
        .interaction(&[INFORMANT])
        .battlefield(P0, &[PLAINS, PLAINS])
        .permanents(P0, watchers)
        .hand(P0, &[INFORMANT])
}

/// "Whenever a creature you control connives" triggers whatever was discarded, once for each such
/// ability, and also for a creature that has left ([CR 701.50b]): "If a permanent is no longer on
/// the battlefield as an effect instructs it to connive, its last known information is used to
/// determine which object connived and who controlled it."
///
/// [CR 701.50b]: https://yawgatog.com/resources/magic-rules/#R70150b
const CONNIVES: &[Scenario] = &[
    conniving(
        "Glorious Purpose adds a counter to a creature that connived a nonland card away",
        &[Permanent::new(PURPOSE)],
    )
    .hand(P0, &[INFORMANT, GIANT])
    .library(P0, &[ISLAND, ISLAND])
    .actions(&[
        ME.casts(INFORMANT),
        Resolve,
        Resolve,
        ME.picks(GIANT),
        ME.counters(INFORMANT, CounterKind::PlusOne, 1),
        stack(1),
        Resolve,
        ME.counters(INFORMANT, CounterKind::PlusOne, 2),
        ME.counters(PURPOSE, CounterKind::Plan, 1),
    ]),
    conniving(
        "two Glorious Purposes each trigger on a creature that connived a land away",
        &[Permanent::new(PURPOSE), Permanent::new(PURPOSE)],
    )
    .library(P0, &[ISLAND, ISLAND])
    .actions(&[
        ME.casts(INFORMANT),
        Resolve,
        Resolve,
        ME.counters(INFORMANT, CounterKind::PlusOne, 0),
        stack(2),
        Resolve,
        Resolve,
        ME.counters(INFORMANT, CounterKind::PlusOne, 2),
    ]),
    conniving(
        "Glorious Purpose gets a plan counter for a creature that left before it connived",
        &[Permanent::new(PURPOSE), Permanent::new(MOUNTAIN)],
    )
    .interaction(&[INFORMANT, SHOCK])
    .hand(P0, &[INFORMANT, SHOCK])
    .library(P0, &[ISLAND, ISLAND])
    .actions(&[
        ME.casts(INFORMANT),
        Resolve,
        ME.casts(SHOCK),
        ME.targets(INFORMANT),
        Resolve,
        ME.has(Zone::Graveyard, INFORMANT, 1),
        Resolve,
        ME.has(Zone::Graveyard, ISLAND, 1),
        stack(1),
        Resolve,
        ME.counters(PURPOSE, CounterKind::Plan, 1),
    ]),
    // The creature that Baron Strucker's ability triggered on dies before it has it connive.
    Scenario::new("a Villain that left still connives for Baron Strucker, HYDRA Overlord")
        .interaction(&[STRUCKER, CATS, SHOCK])
        .battlefield(P0, &[PURPOSE, STRUCKER, FOREST, MOUNTAIN])
        .hand(P0, &[CATS, SHOCK])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(CATS),
            Resolve,
            ME.casts(SHOCK),
            ME.targets(CATS),
            Resolve,
            ME.has(Zone::Graveyard, CATS, 1),
            Resolve,
            ME.yes(),
            ME.has(Zone::Graveyard, ISLAND, 1),
            stack(1),
            Resolve,
            ME.counters(PURPOSE, CounterKind::Plan, 1),
        ]),
    Scenario::new("Glorious Purpose ignores an opponent's creature that connives")
        .interaction(&[INFORMANT])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[PURPOSE])
        .battlefield(P1, &[PLAINS, PLAINS])
        .hand(P1, &[INFORMANT])
        .library(P1, &[ISLAND, ISLAND])
        .actions(&[
            THEM.casts(INFORMANT),
            Resolve,
            Resolve,
            THEM.has(Zone::Graveyard, ISLAND, 1),
            stack(0),
            ME.counters(PURPOSE, CounterKind::Plan, 0),
        ]),
    // The opponent takes the creature and kills it, so they last controlled it.
    conniving(
        "a stolen creature that has left connives for the player who last controlled it",
        &[Permanent::new(PURPOSE)],
    )
    .interaction(&[INFORMANT, ANGER, SHOCK])
    .library(P0, &[ISLAND, ISLAND])
    .battlefield(
        P1,
        &[
            PURPOSE, GIANT, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
        ],
    )
    .hand(P1, &[ANGER, SHOCK])
    .library(P1, &[ISLAND, ISLAND])
    .actions(&[
        ME.casts(INFORMANT),
        Resolve,
        ME.passes(),
        THEM.casts(ANGER),
        THEM.targets(INFORMANT),
        Resolve,
        ME.passes(),
        THEM.casts(SHOCK),
        THEM.targets(INFORMANT),
        Resolve,
        ME.has(Zone::Graveyard, INFORMANT, 1),
        Resolve,
        THEM.has(Zone::Graveyard, ISLAND, 1),
        ME.has(Zone::Graveyard, ISLAND, 0),
        ME.counters(PURPOSE, CounterKind::Plan, 0),
        THEM.counters(PURPOSE, CounterKind::Plan, 1),
    ]),
    POD.titled("in a game of three, only the conniving player's Glorious Purpose triggers")
        .interaction(&[
            INFORMANT,
            names::ADELINE_RESPLENDENT_CATHAR,
            names::URZA_LORD_HIGH_ARTIFICER,
            names::REKI_THE_HISTORY_OF_KAMIGAWA,
        ])
        .battlefield(P0, &[PURPOSE, PLAINS, PLAINS])
        .battlefield(P1, &[PURPOSE])
        .hand(P0, &[INFORMANT])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(INFORMANT),
            Resolve,
            Resolve,
            stack(1),
            Resolve,
            ME.counters(PURPOSE, CounterKind::Plan, 1),
            THEM.counters(PURPOSE, CounterKind::Plan, 0),
        ]),
];

/// The sixth plan counter has the enchantment sacrificed, and the cards exiled that were not cast
/// go to the hand, the lands among them.
const SIXTH_COUNTER: &[Scenario] = &[conniving(
    "Glorious Purpose's sixth plan counter casts one spell and takes the other cards",
    &[Permanent::new(PURPOSE).counters(CounterKind::Plan, 5)],
)
.library(
    P0,
    &[ISLAND, props::VANILLA.card, GIANT, PLAINS, PLAINS, MOUNTAIN],
)
.actions(&[
    ME.casts(INFORMANT),
    Resolve,
    Resolve,
    Resolve,
    Resolve,
    ME.has(Zone::Graveyard, PURPOSE, 1),
    ME.chooses(vellum_engine::DecisionKind::CastOffer, props::VANILLA.card),
    ME.answers(
        vellum_engine::DecisionKind::CastOffer,
        vellum_scenario::Pick::Pass,
    ),
    ME.has(Zone::Hand, GIANT, 1),
    ME.has(Zone::Hand, PLAINS, 2),
    ME.has_cards(Zone::Exile, 0),
    ME.library_top(&[MOUNTAIN]),
    Resolve,
    ME.controls(props::VANILLA.card, 1),
])];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (names::LEDGER_SHREDDER, SCENARIOS),
    (RAFFINE, CONNIVE_TWO),
    (PURPOSE, CONNIVES),
    (PURPOSE, SIXTH_COUNTER),
];
