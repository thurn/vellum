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

const DAMAGE: &str = names::NO_ADMITTANCE;
const BEAR: &str = props::VANILLA.card;
const BOUNCE: &str = props::REMOVAL.card;
const M: &str = names::MOUNTAIN;
const SEASON: &str = names::DOUBLING_SEASON;
const VORINCLEX: &str = names::VORINCLEX_MONSTROUS_RAIDER;
const CUTPURSE: &str = names::CRAFTY_CUTPURSE;

const DAMAGE_AND_EMPOWER: &[Scenario] = &[
    // Nothing tells the two new tokens apart, so Vellum asks no choice between them. The one
    // that gets no counters has no loyalty, and leaves once the spell has resolved (CR 704.5i).
    Scenario::new("Empower Jace adds to one of the two Jace tokens that Doubling Season creates")
        .interaction(&[SEASON])
        .hand(P0, &[DAMAGE])
        .battlefield(P0, &[SEASON, M, M])
        .actions(&[
            ME.casts(DAMAGE),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            ME.controls(TOKEN, 1),
            ME.has_loyalty(TOKEN, 2),
        ]),
    Scenario::new("Empower Jace adds to one of two Jace tokens and leaves the other as it was")
        .hand(P0, &[DAMAGE])
        .battlefield(P0, &[M, M])
        .permanents(
            P0,
            &[
                Permanent::token(TOKEN).counters(CounterKind::Loyalty, 2),
                Permanent::token(TOKEN).counters(CounterKind::Loyalty, 5),
            ],
        )
        .actions(&[
            ME.casts(DAMAGE),
            ME.targets_player(THEM),
            Resolve,
            ME.picks(TOKEN),
            ME.controls(TOKEN, 2),
            ME.has_loyalty(TOKEN, 3),
        ]),
    // Half of one counter, rounded down, is none.
    Scenario::new("A Jace token whose loyalty counters Vorinclex halves to none does not stay")
        .interaction(&[VORINCLEX])
        .hand(P0, &[DAMAGE])
        .battlefield(P0, &[M, M])
        .battlefield(P1, &[VORINCLEX])
        .actions(&[
            ME.casts(DAMAGE),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            ME.controls(TOKEN, 0),
        ]),
    // The player who empowers Jace controls no Jace token to choose, so none gets counters.
    Scenario::new("A Jace token created under an opponent's control gets no loyalty counters")
        .interaction(&[CUTPURSE])
        .hand(P0, &[DAMAGE])
        .hand(P1, &[CUTPURSE])
        .battlefield(P0, &[M, M])
        .battlefield(P1, &[I; 4])
        .actions(&[
            ME.casts(DAMAGE),
            ME.targets_player(THEM),
            THEM.casts(CUTPURSE),
            Resolve,
            Resolve,
            THEM.life(17),
            ME.controls(TOKEN, 0),
            THEM.controls(TOKEN, 0),
        ]),
    // CR 608.2b: "If all its targets, for every instance of the word “target,” are now illegal,
    // the spell or ability doesn't resolve."
    Scenario::new("A spell whose only target is gone does not empower Jace")
        .hand(P0, &[DAMAGE])
        .battlefield(P0, &[BEAR, M, M])
        .battlefield(P1, &[I, I, I])
        .hand(P1, &[BOUNCE])
        .actions(&[
            ME.casts(DAMAGE),
            ME.targets(BEAR),
            THEM.casts(BOUNCE),
            THEM.targets(BEAR),
            Resolve,
            ME.has(Zone::Graveyard, DAMAGE, 1),
            ME.controls(TOKEN, 0),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(SPELL, EMPOWER), (DAMAGE, DAMAGE_AND_EMPOWER)];
