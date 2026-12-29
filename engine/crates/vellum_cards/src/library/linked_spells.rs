//! Spells and abilities that an ability copies, counters or exiles as they are on the stack: a
//! resolving spell linked to the artifact that exiled it, one limit shared by a cast and an
//! activation, a copy of an ability whose source has left, and a spell that suspends itself unless
//! it was cast from exile.

use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::names;

const DIARY: &str = names::RIVER_SONGS_DIARY;
const BILL: &str = names::BILL_POTTS;
const ADRIC: &str = names::ADRIC_MATHEMATICAL_GENIUS;
const RORY: &str = names::RORY_WILLIAMS;
/// "Draw two cards."
const DIVINATION: &str = names::DIVINATION;
const COUNTER: &str = names::COUNTERSPELL;
const BOLT: &str = names::LIGHTNING_BOLT;
/// {W}: target creature gets +1/+0. Draw a card.
const STRIKE: &str = names::DEFIANT_STRIKE;
/// Equip {1}.
const SCIMITAR: &str = names::LEONIN_SCIMITAR;
/// "Sacrifice this creature: It deals 1 damage to any target."
const FANATIC: &str = names::MOGG_FANATIC;
const ISLAND: &str = names::ISLAND;
const PLAINS: &str = names::PLAINS;
const MOUNTAIN: &str = names::MOUNTAIN;
const CLUE: &str = "Clue Token";

const DIARIES: &[Scenario] = &[
    Scenario::new("River Song's Diary exiles each player's resolving spell")
        .interaction(&[BOLT, DIVINATION])
        .battlefield(P0, &[DIARY, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[DIVINATION])
        .library(P0, &[ISLAND; 5])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.casts(DIVINATION),
            Resolve,
            Resolve,
            ME.has(Zone::Exile, DIVINATION, 1),
            ME.has(Zone::Hand, ISLAND, 2),
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            Resolve,
            THEM.has(Zone::Exile, BOLT, 1),
            ME.life(17),
        ]),
    Scenario::new("a countered spell is not exiled with River Song's Diary")
        .interaction(&[DIVINATION])
        .battlefield(P0, &[DIARY, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[DIVINATION])
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[COUNTER])
        .actions(&[
            ME.casts(DIVINATION),
            Resolve,
            ME.passes(),
            THEM.casts(COUNTER),
            Resolve,
            ME.has(Zone::Graveyard, DIVINATION, 1),
            THEM.has(Zone::Exile, COUNTER, 1),
        ]),
    Scenario::new("River Song's Diary casts one of four cards at random")
        .interaction(&[DIVINATION])
        .at(2, P1, TurnStep::PostcombatMain)
        .permanents(P0, &[Permanent::new(DIARY).exiled_with(&[DIVINATION; 4])])
        .library(P0, &[ISLAND; 6])
        .library(P1, &[ISLAND; 4])
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, DIVINATION),
            ME.has(Zone::Exile, DIVINATION, 3),
            Resolve,
            ME.has(Zone::Hand, ISLAND, 2),
            // It was cast from exile and not from a hand.
            ME.has(Zone::Graveyard, DIVINATION, 1),
        ]),
    Scenario::new("three cards exiled with River Song's Diary are not enough")
        .interaction(&[DIVINATION])
        .at(2, P1, TurnStep::PostcombatMain)
        .permanents(P0, &[Permanent::new(DIARY).exiled_with(&[DIVINATION; 3])])
        .library(P0, &[ISLAND; 6])
        .library(P1, &[ISLAND; 4])
        .actions(&[
            advance_to(3, TurnStep::Draw),
            ME.has(Zone::Exile, DIVINATION, 3),
        ]),
];

/// Bill Potts with what an equip and two spells cost.
const AIMED_AT_BILL: Scenario = Scenario::setup()
    .interaction(&[STRIKE])
    .battlefield(P0, &[BILL, SCIMITAR, PLAINS, PLAINS])
    .library(P0, &[ISLAND; 6]);

const ONE_LIMIT: &[Scenario] = &[
    AIMED_AT_BILL
        .titled("Bill Potts copies the first of two spells aimed at Bill")
        .hand(P0, &[STRIKE, STRIKE])
        .actions(&[
            ME.casts(STRIKE),
            Resolve,
            Resolve,
            Resolve,
            ME.pt(BILL, 4, 4),
            ME.casts(STRIKE),
            Resolve,
            ME.pt(BILL, 5, 4),
            ME.has(Zone::Hand, ISLAND, 3),
        ]),
    AIMED_AT_BILL
        .titled("an ability and a spell share Bill Potts's once each turn")
        .hand(P0, &[STRIKE])
        .actions(&[
            ME.activates(SCIMITAR, 1),
            Resolve,
            Resolve,
            Resolve,
            ME.pt(BILL, 3, 5),
            ME.casts(STRIKE),
            Resolve,
            ME.pt(BILL, 4, 5),
            ME.has(Zone::Hand, ISLAND, 1),
        ]),
];

const COPIED: &[Scenario] = &[
    Scenario::new("Adric copies an ability whose source was sacrificed for it")
        .interaction(&[FANATIC])
        .battlefield(P0, &[ADRIC, FANATIC, ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.activates(FANATIC, 0),
            ME.targets_player(THEM),
            ME.has(Zone::Graveyard, FANATIC, 1),
            ME.activates(ADRIC, 0),
            Resolve,
            ME.targets_player(THEM),
            Resolve,
            THEM.life(19),
            Resolve,
            THEM.life(18),
        ]),
    Scenario::new("Adric counters an opponent's ability")
        .interaction(&[FANATIC, BOLT])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[ADRIC, ISLAND, ISLAND])
        .battlefield(P1, &[FANATIC, MOUNTAIN])
        // The Lightning Bolt lets the opponent respond, so the ability waits on the stack.
        .hand(P1, &[BOLT])
        .actions(&[
            THEM.activates(FANATIC, 0),
            THEM.targets_player(ME),
            THEM.passes(),
            ME.activates(ADRIC, 1),
            Resolve,
            ME.has(Zone::Graveyard, ADRIC, 1),
            ME.life(20),
        ]),
];

const SUSPENDED: &[Scenario] =
    &[
        Scenario::new("Rory Williams suspends itself and later enters from exile")
            .battlefield(P0, &[PLAINS, ISLAND])
            .hand(P0, &[RORY])
            .library(P0, &[ISLAND; 8])
            .library(P1, &[ISLAND; 8])
            .actions(&[
                ME.casts(RORY),
                Resolve,
                ME.has(Zone::Exile, RORY, 1),
                ME.controls(CLUE, 1),
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                advance_to(5, TurnStep::Upkeep),
                Resolve,
                advance_to(7, TurnStep::Upkeep),
                Resolve,
                Resolve,
                ME.chooses(DecisionKind::CastOffer, RORY),
                Resolve,
                ME.controls(RORY, 1),
                ME.counters(RORY, CounterKind::Time, 0),
                ME.controls(CLUE, 1),
            ]),
    ];

pub(super) static BY_CARD: &[(&str, &[Scenario])] = &[
    (DIARY, DIARIES),
    (BILL, ONE_LIMIT),
    (ADRIC, COPIED),
    (RORY, SUSPENDED),
];
