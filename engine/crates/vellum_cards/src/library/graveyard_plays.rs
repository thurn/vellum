//! A permanent's permission to play a land or cast a spell from a graveyard once each turn
//! ([`vellum_card::Ability::play_from_graveyard_each_turn`]), and a card cast from its own
//! graveyard for another cost that no keyword names
//! ([`vellum_card::CastingOption::FromGraveyardAlt`]).

use vellum_card::Castings;
use vellum_card::FaceIx;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::{names, props};

const PARAGON: &str = names::SERRA_PARAGON;
/// She can't attack yet, so that no turn asks whether she does.
const ARRIVED: Permanent = Permanent::new(PARAGON).sick();
/// A creature for {0}, which its owner can always cast in their main phase.
const THOPTER: &str = props::COLORLESS_CREATURE.card;
const SQUEE: &str = names::SQUEE_DUBIOUS_MONARCH;
/// A 2/1 creature for {1}{U}.
const ELK: &str = props::VANILLA.card;
const GISA_AND_GERALF: &str = names::GISA_AND_GERALF;
/// A Zombie creature for {B}.
const GHOUL: &str = names::DIREGRAF_GHOUL;
const DANITHA: &str = names::DANITHA_NEW_BENALIAS_LIGHT;
/// An Equipment for {1}, with equip {1}.
const EQUIPMENT: &str = props::EQUIPMENT.card;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const SWAMP: &str = names::SWAMP;
const MURDER: &str = names::MURDER;
const STONE_RAIN: &str = names::STONE_RAIN;

/// The land and the spell share one use each turn, and what is played gains the ability.
const PLAYS: &[Scenario] = &[
    Scenario::new("Serra Paragon plays a land from the graveyard, and then no spell that turn")
        .permanents(
            P0,
            &[ARRIVED, Permanent::new(ISLAND), Permanent::new(ISLAND)],
        )
        .graveyard(P0, &[ISLAND, ELK])
        .library(P0, &[ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND])
        .hand(P0, &[THOPTER])
        .actions(&[
            ME.plays(ISLAND),
            ME.controls(ISLAND, 3),
            // Passing, or the creature in hand.
            ME.deciding(DecisionKind::Priority, 2),
            // A new turn, a new permission.
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts(ELK),
            Resolve,
            ME.controls(ELK, 1),
        ]),
    Scenario::new("Serra Paragon casts a spell from the graveyard, and then plays no land from it")
        .permanents(
            P0,
            &[ARRIVED, Permanent::new(ISLAND), Permanent::new(ISLAND)],
        )
        .graveyard(P0, &[ISLAND, ELK])
        .hand(P0, &[THOPTER])
        .actions(&[
            ME.casts(ELK),
            Resolve,
            ME.controls(ELK, 1),
            ME.deciding(DecisionKind::Priority, 2),
        ]),
    Scenario::new("Two Serra Paragons let their controller play a land and cast a spell")
        .permanents(
            P0,
            &[
                ARRIVED,
                ARRIVED,
                Permanent::new(ISLAND),
                Permanent::new(ISLAND),
            ],
        )
        .graveyard(P0, &[ISLAND, ELK])
        .actions(&[
            ME.casts(ELK),
            Resolve,
            ME.controls(ELK, 1),
            ME.plays(ISLAND),
            ME.controls(ISLAND, 3),
        ]),
    Scenario::new("Lurrus's permission is used before Serra Paragon's, which is left for a land")
        .interaction(&[names::LURRUS_OF_THE_DREAM_DEN])
        .permanents(
            P0,
            &[
                ARRIVED,
                Permanent::new(names::LURRUS_OF_THE_DREAM_DEN).sick(),
                Permanent::new(ISLAND),
                Permanent::new(ISLAND),
            ],
        )
        .graveyard(P0, &[ISLAND, ELK])
        .hand(P0, &[THOPTER])
        .actions(&[
            ME.casts(ELK),
            Resolve,
            ME.plays(ISLAND),
            ME.controls(ISLAND, 3),
            ME.deciding(DecisionKind::Priority, 2),
        ]),
    Scenario::new("A creature cast with Serra Paragon for an X of 2 is exiled as it dies")
        .interaction(&[MURDER, names::ENDLESS_ONE])
        .permanents(
            P0,
            &[ARRIVED, Permanent::new(ISLAND), Permanent::new(ISLAND)],
        )
        .graveyard(P0, &[names::ENDLESS_ONE])
        .battlefield(P1, &[SWAMP, SWAMP, SWAMP])
        .hand(P1, &[MURDER])
        .actions(&[
            ME.casts(names::ENDLESS_ONE),
            ME.x(2),
            Resolve,
            ME.passes(),
            THEM.casts(MURDER),
            THEM.targets(names::ENDLESS_ONE),
            Resolve,
            ME.has(Zone::Exile, names::ENDLESS_ONE, 1),
            ME.life(22),
        ]),
    Scenario::new("A creature cast with Serra Paragon is exiled as it dies, once she has left")
        .interaction(&[MURDER])
        .permanents(
            P0,
            &[ARRIVED, Permanent::new(ISLAND), Permanent::new(ISLAND)],
        )
        .graveyard(P0, &[ELK])
        .battlefield(P1, &[SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP])
        .hand(P1, &[MURDER, MURDER])
        .actions(&[
            ME.casts(ELK),
            Resolve,
            ME.passes(),
            THEM.casts(MURDER),
            THEM.targets(PARAGON),
            Resolve,
            ME.has(Zone::Graveyard, PARAGON, 1),
            ME.life(20),
            ME.passes(),
            THEM.casts(MURDER),
            // And then the ability that the Elk gained.
            Resolve,
            ME.has(Zone::Exile, ELK, 1),
            ME.life(22),
        ]),
    Scenario::new("A land played with Serra Paragon is exiled as it is destroyed")
        .interaction(&[STONE_RAIN])
        .permanents(P0, &[ARRIVED])
        .graveyard(P0, &[ISLAND])
        .library(P0, &[ISLAND, ISLAND])
        .library(P1, &[SWAMP, SWAMP])
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P1, &[STONE_RAIN])
        .actions(&[
            ME.plays(ISLAND),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(STONE_RAIN),
            THEM.targets(ISLAND),
            Resolve,
            Resolve,
            ME.has(Zone::Exile, ISLAND, 1),
            ME.life(22),
        ]),
];

/// Squee cast for the cost that his own ability gives.
const SQUEE_FROM_GRAVEYARD: Action = Action::Cast {
    player: P0,
    card: SQUEE,
    face: FaceIx::FRONT,
    costs: Castings::only(0),
};

/// The cost is paid only to cast the card from its owner's graveyard, as often as they can pay it.
const ALTERNATIVE_COST: &[Scenario] = &[
    Scenario::new("Squee, Dubious Monarch is cast from the graveyard for four other cards")
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .graveyard(P0, &[SQUEE, ISLAND, ISLAND, ISLAND, ISLAND])
        .actions(&[
            SQUEE_FROM_GRAVEYARD,
            ME.has(Zone::Exile, ISLAND, 4),
            ME.tapped(MOUNTAIN, 4),
            Resolve,
            ME.controls(SQUEE, 1),
        ]),
    Scenario::new("Squee, Dubious Monarch stays in the graveyard with three other cards")
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .graveyard(P0, &[SQUEE, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[THOPTER])
        .actions(&[ME.deciding(DecisionKind::Priority, 2)]),
    Scenario::new("Squee, Dubious Monarch is cast from hand for his mana cost alone")
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .graveyard(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[SQUEE])
        .actions(&[
            ME.casts(SQUEE),
            Resolve,
            ME.controls(SQUEE, 1),
            ME.has(Zone::Graveyard, ISLAND, 4),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
/// Gisa and Geralf's permission covers one Zombie creature spell each turn.
const ZOMBIE_CAST: &[Scenario] =
    &[
        Scenario::new("Gisa and Geralf cast one Zombie from the graveyard a turn")
            .interaction(&[GHOUL])
            .permanents(
                P0,
                &[
                    Permanent::new(GISA_AND_GERALF).sick(),
                    Permanent::new(SWAMP),
                    Permanent::new(SWAMP),
                    Permanent::new(ISLAND),
                ],
            )
            .graveyard(P0, &[GHOUL, GHOUL, ELK])
            .actions(&[
                // Passing, or a Zombie: not the creature that isn't one.
                ME.deciding(DecisionKind::Priority, 2),
                ME.casts(GHOUL),
                Resolve,
                ME.controls(GHOUL, 1),
                ME.has(Zone::Graveyard, GHOUL, 1),
                // The permission is used: only passing is left.
                ME.deciding(DecisionKind::Priority, 1),
            ]),
    ];

/// Danitha's permission covers one Aura or Equipment spell each turn.
const EQUIPMENT_CAST: &[Scenario] =
    &[
        Scenario::new("Danitha casts one Equipment from the graveyard a turn")
            .permanents(
                P0,
                &[
                    Permanent::new(DANITHA).sick(),
                    Permanent::new(ISLAND),
                    Permanent::new(ISLAND),
                ],
            )
            .graveyard(P0, &[EQUIPMENT, EQUIPMENT, ELK])
            .actions(&[
                // Passing, or an Equipment: not the creature.
                ME.deciding(DecisionKind::Priority, 2),
                ME.casts(EQUIPMENT),
                Resolve,
                ME.controls(EQUIPMENT, 1),
                ME.has(Zone::Graveyard, EQUIPMENT, 1),
                // The permission is used: passing, or equipping Danitha.
                ME.deciding(DecisionKind::Priority, 2),
            ]),
    ];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (PARAGON, PLAYS),
    (SQUEE, ALTERNATIVE_COST),
    (GISA_AND_GERALF, ZOMBIE_CAST),
    (DANITHA, EQUIPMENT_CAST),
];
