//! Empower Jace: whose Jace gets the loyalty counters, and what the token it creates can do.

use vellum_card::CounterKind;
use vellum_engine::Zone;
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM};

use crate::{names, props};

const SPELL: &str = names::PROTEGES_AWAKENING;
const TOKEN: &str = vellum_card::JACE_TOKEN.name;
const WALKER: &str = props::PLANESWALKER.card;
const I: &str = names::ISLAND;

const EMPOWER: &[Scenario] = &[
    Scenario::new("The Jace token that empower Jace creates draws a card for three loyalty")
        .hand(P0, &[SPELL])
        .battlefield(P0, &[I; 4])
        .library(P0, &[I, I, I])
        .actions(&[
            ME.casts(SPELL),
            Resolve,
            ME.controls(TOKEN, 1),
            ME.has_loyalty(TOKEN, 6),
            ME.has(Zone::Hand, I, 1),
            ME.activates(TOKEN, 1),
            ME.has_loyalty(TOKEN, 3),
            Resolve,
            ME.has(Zone::Hand, I, 2),
        ]),
    Scenario::new("The Jace token that empower Jace creates surveils 1 for one loyalty")
        .hand(P0, &[SPELL])
        .battlefield(P0, &[I; 4])
        .library(P0, &[I, names::PLAINS, I])
        .actions(&[
            ME.casts(SPELL),
            Resolve,
            ME.activates(TOKEN, 0),
            ME.has_loyalty(TOKEN, 5),
            Resolve,
            ME.picks_up_to(names::PLAINS),
            ME.has(Zone::Graveyard, names::PLAINS, 1),
            ME.library_top(&[I]),
        ]),
    Scenario::new("Empower Jace adds to a Jace token already there and not to a Jace card")
        .hand(P0, &[SPELL])
        .battlefield(P0, &[I, I, I, I, WALKER])
        .permanents(
            P0,
            &[Permanent::token(TOKEN).counters(CounterKind::Loyalty, 2)],
        )
        .permanents(
            P1,
            &[Permanent::token(TOKEN).counters(CounterKind::Loyalty, 1)],
        )
        .library(P0, &[I, I])
        .actions(&[
            ME.casts(SPELL),
            Resolve,
            ME.controls(TOKEN, 1),
            ME.has_loyalty(TOKEN, 8),
            ME.has_loyalty(WALKER, 3),
            THEM.has_loyalty(TOKEN, 1),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(SPELL, EMPOWER)];
