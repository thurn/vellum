//! Instructions that read or act on what the one before them attached, a creature removed from
//! combat, and a counter put or removed as the player chooses: Assassin Gauntlet, Hidden Blade,
//! Hunter's Bow, Ratonhnhaké꞉ton, Reconnaissance and Sigurd, Jarl of Ravensthorpe.

use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Pick, Resolve, THEM, advance_to};

use crate::{names, props};

const GAUNTLET: &str = names::ASSASSIN_GAUNTLET;
const BLADE: &str = names::HIDDEN_BLADE;
const BOW: &str = names::HUNTERS_BOW;
const RATONHNHAKE_TON: &str = names::RATONHNHAKE_TON;
const RECONNAISSANCE: &str = names::RECONNAISSANCE;
const SIGURD: &str = names::SIGURD_JARL_OF_RAVENSTHORPE;
const SAGA: &str = names::HISTORY_OF_BENALIA;
/// A second Saga, so that the ability's target is a choice.
const OTHER_SAGA: &str = names::URZAS_SAGA;
/// A 2/1.
const MINE: &str = props::VANILLA.card;
const THEIRS: &str = props::FLIER.card;
const EQUIPMENT: &str = props::EQUIPMENT.card;

/// An instruction after "attach it to target creature" reads what the Equipment then gives it.
const TAPS: &[Scenario] =
    &[
        Scenario::new("Assassin Gauntlet attaches and taps the opponent's creatures")
            .hand(P0, &[GAUNTLET])
            .battlefield(P0, &[MINE, names::ISLAND, names::ISLAND, names::ISLAND])
            .battlefield(P1, &[THEIRS])
            .actions(&[
                ME.casts(GAUNTLET),
                Resolve,
                ME.answers(DecisionKind::TargetCount, Pick::Number { n: 1 }),
                Resolve,
                THEM.tapped(THEIRS, 1),
                ME.pt(MINE, 3, 2),
            ]),
    ];

const GIVES_DEATHTOUCH: &[Scenario] =
    &[
        Scenario::new("Hidden Blade attaches as it enters and then looks at the creature")
            .hand(P0, &[BLADE])
            .battlefield(P0, &[MINE, names::ISLAND, names::ISLAND])
            .actions(&[ME.casts(BLADE), Resolve, Resolve, ME.pt(MINE, 3, 1)]),
    ];

const DEALS_DAMAGE: &[Scenario] =
    &[
        Scenario::new("Hunter's Bow attaches and the creature deals damage")
            .hand(P0, &[BOW])
            .battlefield(P0, &[MINE, names::FOREST, names::FOREST])
            .battlefield(P1, &[MINE])
            .actions(&[
                ME.casts(BOW),
                Resolve,
                ME.answers(DecisionKind::TargetCount, Pick::Number { n: 1 }),
                Resolve,
                THEM.controls(MINE, 0),
            ]),
    ];

/// The reflexive ability returns an Equipment and attaches it to the token just created.
const RETURNS_AND_ATTACHES: &[Scenario] =
    &[
        Scenario::new("Ratonhnhaké꞉ton returns an Equipment and attaches it to the Assassin")
            .battlefield(P0, &[RATONHNHAKE_TON])
            .graveyard(P0, &[EQUIPMENT])
            .actions(&[
                ME.attacks_with(RATONHNHAKE_TON),
                advance_to(1, TurnStep::CombatDamage),
                Resolve,
                Resolve,
                ME.controls(EQUIPMENT, 1),
                ME.token_pt("Assassin Token", 2, 2),
            ]),
    ];

/// A creature removed from combat deals no combat damage, and is untapped.
const REMOVES_FROM_COMBAT: &[Scenario] =
    &[
        Scenario::new("Reconnaissance takes an attacker out of combat")
            .battlefield(P0, &[RECONNAISSANCE, MINE])
            .actions(&[
                ME.attacks_with(MINE),
                ME.activates(RECONNAISSANCE, 0),
                Resolve,
                ME.tapped(MINE, 0),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(20),
            ]),
    ];

/// "Put a lore counter on target Saga you control or remove one from it."
const PUTS_OR_REMOVES: &[Scenario] = &[
    Scenario::new("Sigurd removes a lore counter from a Saga")
        .interaction(&[SAGA, OTHER_SAGA])
        .battlefield(P0, &[SIGURD, names::PLAINS])
        .permanents(
            P0,
            &[
                Permanent::new(SAGA).counters(CounterKind::Lore, 2),
                Permanent::new(OTHER_SAGA).counters(CounterKind::Lore, 1),
            ],
        )
        .actions(&[
            ME.attacks_with(SIGURD),
            ME.activates(SIGURD, 0),
            ME.targets(SAGA),
            Resolve,
            ME.no(),
            ME.counters(SAGA, CounterKind::Lore, 1),
        ]),
    Scenario::new("Sigurd puts a lore counter on a Saga that has none")
        .interaction(&[SAGA, OTHER_SAGA])
        .battlefield(P0, &[SIGURD, names::PLAINS])
        .permanents(
            P0,
            &[
                Permanent::new(SAGA),
                Permanent::new(OTHER_SAGA).counters(CounterKind::Lore, 1),
            ],
        )
        .actions(&[
            ME.attacks_with(SIGURD),
            ME.activates(SIGURD, 0),
            ME.targets(SAGA),
            Resolve,
            ME.counters(SAGA, CounterKind::Lore, 1),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (GAUNTLET, TAPS),
    (BLADE, GIVES_DEATHTOUCH),
    (BOW, DEALS_DAMAGE),
    (RATONHNHAKE_TON, RETURNS_AND_ATTACHES),
    (RECONNAISSANCE, REMOVES_FROM_COMBAT),
    (SIGURD, PUTS_OR_REMOVES),
];
