//! Triggered mana additions (`Added::AnyColor`) and non-mana "is tapped for mana" triggers
//! (`TriggerEvent::TappedForMana`, CR 106.12a, CR 605.1b, CR 605.5a).

use vellum_engine::TurnStep;
use vellum_engine::card::ManaColor;
use vellum_engine::state::Zone;
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::names;

pub const FERTILE_GROUND: &str = names::FERTILE_GROUND;
pub const BURNING_EARTH: &str = names::BURNING_EARTH;

/// Fertile Ground adds an additional mana of any color when the enchanted land is tapped for
/// mana, so one enchanted Forest pays for a red spell and leaves {G} floating for a green spell.
pub const ANY_COLOR: &[Scenario] =
    &[
        Scenario::new("Fertile Ground on Forest pays for Lightning Bolt and Llanowar Elves")
            .interaction(&[names::LIGHTNING_BOLT, names::LLANOWAR_ELVES])
            .battlefield(P0, &[names::FOREST, names::PLAINS])
            .hand(
                P0,
                &[FERTILE_GROUND, names::LIGHTNING_BOLT, names::LLANOWAR_ELVES],
            )
            .library(P0, &[names::PLAINS; 3])
            .library(P1, &[names::PLAINS; 3])
            .actions(&[
                ME.casts(FERTILE_GROUND),
                ME.targets(names::FOREST),
                Resolve,
                ME.has(Zone::Battlefield, FERTILE_GROUND, 1),
                advance_to(3, TurnStep::PrecombatMain),
                ME.casts(names::LIGHTNING_BOLT),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(17),
                ME.casts(names::LLANOWAR_ELVES),
                Resolve,
                ME.controls(names::LLANOWAR_ELVES, 1),
                ME.tapped(names::FOREST, 1),
                ME.tapped(names::PLAINS, 0),
                ME.mana(ManaColor::Green, 0),
            ]),
    ];

/// Burning Earth triggers when a player taps a nonbasic land for mana (putting its trigger on
/// the stack above the spell being cast) and ignores basic lands.
pub const TAPPED_FOR_MANA: &[Scenario] = &[
    Scenario::new("Burning Earth deals 1 when Tundra is tapped for Swords to Plowshares")
        .interaction(&[names::SWORDS_TO_PLOWSHARES])
        .battlefield(P0, &[BURNING_EARTH, names::TUNDRA])
        .battlefield(P1, &[names::GRIZZLY_BEARS])
        .hand(P0, &[names::SWORDS_TO_PLOWSHARES])
        .actions(&[
            ME.casts(names::SWORDS_TO_PLOWSHARES),
            stack(2),
            Resolve,
            ME.life(19),
            Resolve,
            THEM.has(Zone::Exile, names::GRIZZLY_BEARS, 1),
        ]),
    Scenario::new("Burning Earth ignores a basic Plains tapped for Swords to Plowshares")
        .interaction(&[names::SWORDS_TO_PLOWSHARES])
        .battlefield(P0, &[BURNING_EARTH, names::PLAINS])
        .battlefield(P1, &[names::GRIZZLY_BEARS])
        .hand(P0, &[names::SWORDS_TO_PLOWSHARES])
        .actions(&[
            ME.casts(names::SWORDS_TO_PLOWSHARES),
            stack(1),
            Resolve,
            ME.life(20),
            THEM.has(Zone::Exile, names::GRIZZLY_BEARS, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (names::FERTILE_GROUND, ANY_COLOR),
    (names::BURNING_EARTH, TAPPED_FOR_MANA),
];
