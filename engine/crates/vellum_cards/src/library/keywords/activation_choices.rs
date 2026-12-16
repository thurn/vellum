//! Keyword scenarios for Equipment, combat, activation limits and face-down permanents.

use vellum_card::{CounterKind, FaceIx, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::{names, props, tokens};

const BEAR: &str = props::GREEN_CREATURE.card;
const FLIER: &str = props::FLIER.card;
const SAMBAR: &str = props::VANILLA.card;

const NETTLECYST: &str = names::NETTLECYST;
const BRONCO: &str = names::CAUSTIC_BRONCO;
const GUNSHIP: &str = names::WARMAKER_GUNSHIP;
const SCALELORD: &str = names::GUARDIAN_SCALELORD;
const LOOT: &str = names::LOOT_THE_PATHFINDER;
const VILLAIN: &str = names::VOLCANIC_VILLAIN;
const WHISPERWOOD: &str = names::WHISPERWOOD_ELEMENTAL;
const DANCER: &str = names::STRATUS_DANCER;
const GATEKEEPER: &str = names::UNYIELDING_GATEKEEPER;

pub const LIVING_WEAPON: &[Scenario] =
    &[
        Scenario::new("Living weapon attaches Nettlecyst as it creates the Germ")
            .hand(P0, &[NETTLECYST])
            .battlefield(
                P0,
                &[
                    props::ARTIFACT.card,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                ],
            )
            .actions(&[
                ME.casts(NETTLECYST),
                Resolve,
                Resolve,
                ME.controls(NETTLECYST, 1),
                ME.token_pt(tokens::PHYREXIAN_GERM_TOKEN, 2, 2),
            ]),
    ];

pub const SADDLE: &[Scenario] =
    &[
        Scenario::new("Saddling Caustic Bronco makes the opponent lose life when it attacks")
            .battlefield(P0, &[BRONCO, FLIER])
            .library(P0, &[SAMBAR, names::ISLAND])
            .actions(&[
                ME.activates(BRONCO, 1),
                Resolve,
                ME.tapped(FLIER, 1),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BRONCO),
                Resolve,
                ME.has(Zone::Hand, SAMBAR, 1),
                ME.life(20),
                THEM.life(18),
            ]),
    ];

pub const STATION: &[Scenario] =
    &[
        Scenario::new("Station adds a creature's power in charge counters to Warmaker Gunship")
            .permanents(
                P0,
                &[Permanent::new(GUNSHIP).counters(CounterKind::Charge, 3)],
            )
            .battlefield(P0, &[FLIER])
            .actions(&[
                ME.creature(GUNSHIP, false),
                ME.activates(GUNSHIP, 1),
                Resolve,
                ME.tapped(FLIER, 1),
                ME.counters(GUNSHIP, CounterKind::Charge, 6),
                ME.creature(GUNSHIP, true),
                ME.pt(GUNSHIP, 4, 3),
            ]),
    ];

pub const BACKUP: &[Scenario] =
    &[
        Scenario::new("Guardian Scalelord's backup lets a Bear return a permanent by attacking")
            .hand(P0, &[SCALELORD])
            .battlefield(
                P0,
                &[
                    BEAR,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                ],
            )
            .graveyard(P0, &[FLIER])
            .actions(&[
                ME.casts(SCALELORD),
                Resolve,
                ME.targets(BEAR),
                Resolve,
                ME.counters(BEAR, CounterKind::PlusOne, 1),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BEAR),
                Resolve,
                ME.controls(FLIER, 1),
            ]),
    ];

pub const EXHAUST: &[Scenario] =
    &[
        Scenario::new("Loot draws three with exhaust and cannot do it again after untapping")
            .battlefield(P0, &[LOOT, names::ISLAND])
            .library(P0, &[FLIER; 4])
            .library(P1, &[names::ISLAND; 2])
            .actions(&[
                ME.can_activate(LOOT, true),
                ME.activates(LOOT, 1),
                Resolve,
                ME.has_cards(Zone::Hand, 3),
                ME.tapped(LOOT, 1),
                advance_to(3, TurnStep::PrecombatMain),
                ME.tapped(LOOT, 0),
                ME.tapped(names::ISLAND, 0),
                ME.can_activate(LOOT, false),
            ]),
    ];

pub const POWER_UP: &[Scenario] =
    &[
        Scenario::new("Volcanic Villain powers up for three mana and cannot do so twice")
            .hand(P0, &[VILLAIN])
            .battlefield(P0, &[names::MOUNTAIN; 12])
            .actions(&[
                ME.casts(VILLAIN),
                Resolve,
                ME.activates(VILLAIN, 0),
                Resolve,
                ME.counters(VILLAIN, CounterKind::PlusOne, 2),
                ME.tapped(names::MOUNTAIN, 6),
                ME.can_activate(VILLAIN, false),
            ]),
    ];

pub const MANIFEST: &[Scenario] =
    &[
        Scenario::new("Whisperwood Elemental manifests a land as a face-down creature")
            .permanents(P0, &[Permanent::new(WHISPERWOOD).sick()])
            .library(P0, &[names::FOREST, names::ISLAND])
            .actions(&[
                advance_to(1, TurnStep::End),
                Resolve,
                ME.face_down(names::FOREST, 1),
                ME.pt(names::FOREST, 2, 2),
                ME.has(Zone::Library, names::ISLAND, 1),
            ]),
    ];

pub const MEGAMORPH: &[Scenario] =
    &[
        Scenario::new("Stratus Dancer gets a +1/+1 counter when turned face up for megamorph")
            .hand(P0, &[DANCER])
            .battlefield(P0, &[names::ISLAND; 5])
            .actions(&[
                ME.casts_face(DANCER, FaceIx::DOWN),
                Resolve,
                ME.face_down(DANCER, 1),
                ME.pt(DANCER, 2, 2),
                Action::TurnFaceUp {
                    player: P0,
                    card: DANCER,
                },
                ME.face_down(DANCER, 0),
                ME.counters(DANCER, CounterKind::PlusOne, 1),
                ME.pt(DANCER, 3, 2),
                ME.tapped(names::ISLAND, 5),
            ]),
    ];

pub const DISGUISE: &[Scenario] =
    &[
        Scenario::new("Disguise casts Unyielding Gatekeeper face down for three generic mana")
            .hand(P0, &[GATEKEEPER])
            .battlefield(P0, &[names::FOREST; 3])
            .actions(&[
                ME.casts_face(GATEKEEPER, FaceIx::DOWN_WARD),
                Resolve,
                ME.face_down(GATEKEEPER, 1),
                ME.pt(GATEKEEPER, 2, 2),
                ME.tapped(names::FOREST, 3),
            ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (names::NETTLECYST, LIVING_WEAPON),
    (names::CAUSTIC_BRONCO, SADDLE),
    (names::WARMAKER_GUNSHIP, STATION),
    (names::GUARDIAN_SCALELORD, BACKUP),
    (names::LOOT_THE_PATHFINDER, EXHAUST),
    (names::VOLCANIC_VILLAIN, POWER_UP),
    (names::WHISPERWOOD_ELEMENTAL, MANIFEST),
    (names::STRATUS_DANCER, MEGAMORPH),
    (names::UNYIELDING_GATEKEEPER, DISGUISE),
];
