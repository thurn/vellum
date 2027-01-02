//! A permanent's permission to play a land or cast a spell from a graveyard once each turn
//! ([`vellum_card::Ability::play_from_graveyard_each_turn`]), and a card cast from its own
//! graveyard for another cost that no keyword names
//! ([`vellum_card::CastingOption::FromGraveyardAlt`]).

use vellum_card::{Castings, CounterKind, FaceIx, ManaColor};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const PARAGON: &str = names::SERRA_PARAGON;
/// She can't attack yet, so that no turn asks whether she does.
const ARRIVED: Permanent = Permanent::new(PARAGON).sick();
/// A creature for {0}, which its owner can always cast in their main phase.
const THOPTER: &str = props::COLORLESS_CREATURE.card;
const LURRUS: &str = names::LURRUS_OF_THE_DREAM_DEN;
const MULDROTHA: &str = names::MULDROTHA_THE_GRAVETIDE;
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

/// A land and a spell that either permission accepts, where Lurrus's says nothing of the spell and
/// Serra Paragon's also lets a land be played.
const LURRUS_AND_PARAGON: Scenario = Scenario::setup()
    .interaction(&[LURRUS])
    .permanents(
        P0,
        &[
            ARRIVED,
            Permanent::new(LURRUS).sick(),
            Permanent::new(ISLAND),
            Permanent::new(ISLAND),
        ],
    )
    .graveyard(P0, &[ISLAND, ELK])
    .hand(P0, &[THOPTER]);

/// The same cards, where either permission accepts the land too.
const MULDROTHA_AND_PARAGON: Scenario = Scenario::setup()
    .interaction(&[MULDROTHA])
    .permanents(
        P0,
        &[
            ARRIVED,
            Permanent::new(MULDROTHA).sick(),
            Permanent::new(ISLAND),
            Permanent::new(ISLAND),
        ],
    )
    .graveyard(P0, &[ISLAND, ELK]);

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
    LURRUS_AND_PARAGON
        .titled("A spell cast with Lurrus's permission leaves Serra Paragon's for a land")
        .actions(&[
            ME.casts(ELK),
            ME.chooses(DecisionKind::ChooseObject, LURRUS),
            Resolve,
            ME.plays(ISLAND),
            ME.controls(ISLAND, 3),
            ME.deciding(DecisionKind::Priority, 2),
        ]),
    LURRUS_AND_PARAGON
        .titled("A spell cast with Serra Paragon's permission beside Lurrus is exiled as it dies")
        .interaction(&[LURRUS, MURDER])
        .battlefield(P1, &[SWAMP, SWAMP, SWAMP])
        .hand(P1, &[MURDER])
        .actions(&[
            ME.casts(ELK),
            ME.chooses(DecisionKind::ChooseObject, PARAGON),
            Resolve,
            // Passing, or the creature in hand: the land in the graveyard waits for a new turn.
            ME.deciding(DecisionKind::Priority, 2),
            ME.passes(),
            THEM.casts(MURDER),
            THEM.targets(ELK),
            // Murder, and then the ability that the Elk gained.
            Resolve,
            ME.has(Zone::Exile, ELK, 1),
            ME.life(22),
        ]),
    Scenario::new("A spell with X cast with Lurrus's permission beside Serra Paragon has X up to 2")
        .interaction(&[LURRUS, names::ENDLESS_ONE])
        .permanents(
            P0,
            &[
                ARRIVED,
                Permanent::new(LURRUS).sick(),
                Permanent::new(ISLAND),
                Permanent::new(ISLAND),
                Permanent::new(ISLAND),
            ],
        )
        .graveyard(P0, &[names::ENDLESS_ONE])
        .actions(&[
            ME.casts(names::ENDLESS_ONE),
            ME.chooses(DecisionKind::ChooseObject, LURRUS),
            // X is 0, 1 or 2, and with Serra Paragon's permission it could be 3.
            ME.deciding(DecisionKind::X, 3),
            ME.x(2),
            Resolve,
            ME.controls(names::ENDLESS_ONE, 1),
        ]),
    MULDROTHA_AND_PARAGON
        .titled("A land played with Muldrotha's permission leaves Serra Paragon's for a spell")
        .actions(&[
            ME.plays(ISLAND),
            ME.chooses(DecisionKind::ChooseObject, MULDROTHA),
            ME.controls(ISLAND, 3),
            ME.casts(ELK),
            ME.chooses(DecisionKind::ChooseObject, PARAGON),
            Resolve,
            ME.controls(ELK, 1),
        ]),
    MULDROTHA_AND_PARAGON
        .titled("A land played with Serra Paragon's permission beside Muldrotha is exiled as it is destroyed")
        .interaction(&[MULDROTHA, STONE_RAIN])
        .library(P0, &[ELK, ELK])
        .library(P1, &[SWAMP, SWAMP])
        .permanents(P0, &[ARRIVED, Permanent::new(MULDROTHA).sick()])
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P1, &[STONE_RAIN])
        .graveyard(P0, &[ISLAND])
        .actions(&[
            ME.plays(ISLAND),
            ME.chooses(DecisionKind::ChooseObject, PARAGON),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(STONE_RAIN),
            THEM.targets(ISLAND),
            Resolve,
            Resolve,
            ME.has(Zone::Exile, ISLAND, 1),
            ME.life(22),
        ]),
    LURRUS_AND_PARAGON
        .titled("Lurrus and Serra Paragon each let the spell be cast, and its caster is asked which")
        .actions(&[ME.casts(ELK), ME.deciding(DecisionKind::ChooseObject, 2)]),
    Scenario::new("Crucible of Worlds lets a land be played without Serra Paragon's permission")
        .interaction(&[names::CRUCIBLE_OF_WORLDS])
        .permanents(P0, &[ARRIVED, Permanent::new(names::CRUCIBLE_OF_WORLDS)])
        .graveyard(P0, &[ISLAND])
        // Serra Paragon, or the button that uses another effect.
        .actions(&[
            ME.plays(ISLAND),
            ME.deciding(DecisionKind::ChooseObject, 2),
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
const ZOMBIE_CAST: &[Scenario] = &[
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
    Scenario::new(
        "Casting a Zombie beside Karador with Gisa and Geralf's permission leaves Karador open for another creature",
    )
    .interaction(&[GHOUL, names::KARADOR_GHOST_CHIEFTAIN])
    .permanents(
        P0,
        &[
            Permanent::new(names::KARADOR_GHOST_CHIEFTAIN).sick(),
            Permanent::new(GISA_AND_GERALF).sick(),
            Permanent::new(SWAMP),
            Permanent::new(ISLAND),
            Permanent::new(ISLAND),
        ],
    )
    .graveyard(P0, &[GHOUL, ELK])
    .actions(&[
        ME.casts(GHOUL),
        ME.chooses(DecisionKind::ChooseObject, GISA_AND_GERALF),
        Resolve,
        ME.controls(GHOUL, 1),
        ME.casts(ELK),
        Resolve,
        ME.controls(ELK, 1),
    ]),
    Scenario::new(
        "Casting a Zombie beside Karador with Karador's permission leaves Gisa and Geralf open for another Zombie",
    )
    .interaction(&[GHOUL, names::KARADOR_GHOST_CHIEFTAIN])
    .permanents(
        P0,
        &[
            Permanent::new(names::KARADOR_GHOST_CHIEFTAIN).sick(),
            Permanent::new(GISA_AND_GERALF).sick(),
            Permanent::new(SWAMP),
            Permanent::new(SWAMP),
            Permanent::new(ISLAND),
            Permanent::new(ISLAND),
        ],
    )
    .graveyard(P0, &[GHOUL, GHOUL, ELK])
    .actions(&[
        ME.casts(GHOUL),
        ME.chooses(DecisionKind::ChooseObject, names::KARADOR_GHOST_CHIEFTAIN),
        Resolve,
        ME.controls(GHOUL, 1),
        // Passing or the second Zombie via Gisa and Geralf, not the non-Zombie Elk.
        ME.deciding(DecisionKind::Priority, 2),
        ME.casts(GHOUL),
        Resolve,
        ME.controls(GHOUL, 2),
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

const JAYA: &str = names::JAYA_BALLARD;
const READY: Permanent = Permanent::new(JAYA).counters(CounterKind::Loyalty, 8);
const RED: Permanent = Permanent::new(MOUNTAIN);
const BOLT: &str = names::LIGHTNING_BOLT;
const JAB: &str = names::FLAME_JAB;
const IMMORTAL: &str = names::SQUEE_THE_IMMORTAL;

const EMBLEM: &[Scenario] = &[
    Scenario::new("The emblem exiles both a countered spell and the next spell")
        .interaction(&[BOLT, JAB])
        .permanents(P0, &[READY, RED, RED])
        .graveyard(P0, &[BOLT, JAB])
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[names::COUNTERSPELL])
        .actions(&[
            ME.activates(JAYA, 2),
            Resolve,
            ME.has(Zone::Graveyard, JAYA, 1),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            THEM.casts(names::COUNTERSPELL),
            ME.has(Zone::Exile, BOLT, 1),
            THEM.life(20),
            ME.casts(JAB),
            ME.targets_player(THEM),
            Resolve,
            ME.has(Zone::Exile, JAB, 1),
            THEM.life(19),
        ]),
    Scenario::new("Retrace leaves the spell in the graveyard for the emblem")
        .interaction(&[JAB])
        .permanents(P0, &[READY, RED, RED])
        .graveyard(P0, &[JAB])
        .hand(P0, &[ISLAND])
        .actions(&[
            ME.activates(JAYA, 2),
            Resolve,
            Action::Cast {
                player: P0,
                card: JAB,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            ME.targets_player(THEM),
            Resolve,
            ME.has(Zone::Graveyard, ISLAND, 1),
            ME.has(Zone::Graveyard, JAB, 1),
            ME.casts(JAB),
            ME.targets_player(THEM),
            Resolve,
            ME.has(Zone::Exile, JAB, 1),
        ]),
    Scenario::new("The emblem allows only the instant during the opponent's upkeep")
        .interaction(&[BOLT, JAB])
        .permanents(P0, &[READY, RED])
        .graveyard(P0, &[BOLT, JAB, THOPTER])
        .actions(&[
            ME.activates(JAYA, 2),
            Resolve,
            advance_to(2, TurnStep::Upkeep),
            THEM.passes(),
            ME.deciding(DecisionKind::Priority, 2),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            ME.has(Zone::Exile, BOLT, 1),
        ]),
    Scenario::new("Neither opponent's graveyard supplies spells for the emblem")
        .interaction(&[BOLT, JAB])
        .seats(3)
        .permanents(P0, &[READY, RED])
        .hand(P0, &[THOPTER])
        .graveyard(P0, &[ELK])
        .graveyard(P1, &[BOLT])
        .graveyard(P2, &[JAB])
        .actions(&[
            ME.activates(JAYA, 2),
            Resolve,
            ME.deciding(DecisionKind::Priority, 2),
        ]),
    Scenario::new("The shared graveyard is the emblem holder's graveyard")
        .interaction(&[BOLT])
        .permanents(P0, &[READY, RED])
        .shared_graveyard(&[BOLT])
        .actions(&[
            ME.activates(JAYA, 2),
            Resolve,
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            ME.has(Zone::Exile, BOLT, 1),
            THEM.has(Zone::Graveyard, BOLT, 0),
        ]),
    Scenario::new("The loyalty ability uses the stack and its mana pays for two spells")
        .interaction(&[IMMORTAL, BOLT, names::LIGHTNING_STRIKE])
        .permanents(
            P0,
            &[Permanent::new(JAYA).counters(CounterKind::Loyalty, 5)],
        )
        .hand(P0, &[IMMORTAL, BOLT, names::LIGHTNING_STRIKE])
        .actions(&[
            ME.activates(JAYA, 0),
            stack(1),
            ME.has_loyalty(JAYA, 6),
            Resolve,
            ME.mana(ManaColor::Red, 3),
            ME.deciding(DecisionKind::Priority, 3),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            ME.mana(ManaColor::Red, 2),
            ME.casts(names::LIGHTNING_STRIKE),
            ME.targets_player(THEM),
            Resolve,
            ME.mana(ManaColor::Red, 0),
            THEM.life(14),
        ]),
    Scenario::new("Discarding one card draws only one")
        .permanents(P0, &[READY])
        .hand(P0, &[ISLAND, SWAMP, MOUNTAIN])
        .library(P0, &[ELK, MOUNTAIN, ISLAND])
        .actions(&[
            ME.activates(JAYA, 1),
            Resolve,
            ME.picks_up_to(SWAMP),
            ME.done_picking(),
            ME.has(Zone::Graveyard, SWAMP, 1),
            ME.has(Zone::Hand, ELK, 1),
            ME.has_cards(Zone::Library, 2),
        ]),
    Scenario::new("Discarding nothing draws nothing")
        .permanents(P0, &[READY])
        .hand(P0, &[ISLAND])
        .library(P0, &[ELK])
        .actions(&[
            ME.activates(JAYA, 1),
            Resolve,
            ME.done_picking(),
            ME.has(Zone::Hand, ISLAND, 1),
            ME.has_cards(Zone::Library, 1),
        ]),
];

const PUBLIC_ZONES: &[Scenario] = &[
    Scenario::new("A creature casts from its owner's graveyard for its printed cost")
        .battlefield(P0, &[MOUNTAIN; 3])
        .graveyard(P0, &[IMMORTAL])
        .actions(&[
            Action::Cast {
                player: P0,
                card: IMMORTAL,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            Resolve,
            ME.tapped(MOUNTAIN, 3),
            ME.controls(IMMORTAL, 1),
        ]),
    Scenario::new("A creature cast from hand can be cast again after exile")
        .interaction(&[names::SWORDS_TO_PLOWSHARES])
        .battlefield(P0, &[MOUNTAIN; 6])
        .hand(P0, &[IMMORTAL])
        .battlefield(P1, &[names::PLAINS])
        .hand(P1, &[names::SWORDS_TO_PLOWSHARES])
        .actions(&[
            ME.casts(IMMORTAL),
            Resolve,
            ME.passes(),
            THEM.casts(names::SWORDS_TO_PLOWSHARES),
            ME.has(Zone::Exile, IMMORTAL, 1),
            ME.casts(IMMORTAL),
            Resolve,
            ME.tapped(MOUNTAIN, 6),
            ME.controls(IMMORTAL, 1),
        ]),
    Scenario::new("A second copy in exile retains its permission after the first is cast")
        .battlefield(P0, &[MOUNTAIN; 6])
        .exile(P0, &[IMMORTAL, IMMORTAL])
        .actions(&[
            ME.casts(IMMORTAL),
            Resolve,
            ME.has(Zone::Exile, IMMORTAL, 1),
            ME.casts(IMMORTAL),
            ME.has(Zone::Exile, IMMORTAL, 0),
            ME.tapped(MOUNTAIN, 6),
        ]),
    Scenario::new("The card's own permission avoids another effect's higher cost")
        .interaction(&[names::ELITE_SPELLBINDER])
        .hand(P0, &[names::ELITE_SPELLBINDER])
        .battlefield(P0, &[names::PLAINS; 3])
        .hand(P1, &[IMMORTAL])
        .battlefield(P1, &[MOUNTAIN; 3])
        .library(P1, &[ISLAND])
        .actions(&[
            ME.casts(names::ELITE_SPELLBINDER),
            Resolve,
            Resolve,
            ME.yes(),
            THEM.has(Zone::Exile, IMMORTAL, 1),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(IMMORTAL),
            THEM.tapped(MOUNTAIN, 3),
            Resolve,
            THEM.controls(IMMORTAL, 1),
        ]),
    Scenario::new("Only the owner can cast the exiled creature")
        .battlefield(P0, &[MOUNTAIN; 3])
        .exile(P1, &[IMMORTAL])
        .hand(P0, &[THOPTER])
        .actions(&[ME.deciding(DecisionKind::Priority, 2)]),
    Scenario::new("One red mana is insufficient in either public zone")
        .battlefield(P0, &[MOUNTAIN, ISLAND, ISLAND])
        .graveyard(P0, &[IMMORTAL])
        .exile(P0, &[IMMORTAL])
        .hand(P0, &[THOPTER])
        .actions(&[ME.deciding(DecisionKind::Priority, 2)]),
    Scenario::new("Neither public zone lets the creature be cast during upkeep")
        .interaction(&[BOLT])
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(P0, &[MOUNTAIN; 3])
        .graveyard(P0, &[IMMORTAL])
        .exile(P0, &[IMMORTAL])
        .hand(P0, &[BOLT])
        .actions(&[ME.deciding(DecisionKind::Priority, 2)]),
    Scenario::new("Grafdigger's Cage stops the cast from the graveyard")
        .interaction(&[names::GRAFDIGGERS_CAGE])
        .battlefield(P0, &[MOUNTAIN; 3])
        .battlefield(P1, &[names::GRAFDIGGERS_CAGE])
        .graveyard(P0, &[IMMORTAL])
        .hand(P0, &[THOPTER])
        .actions(&[ME.deciding(DecisionKind::Priority, 2)]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (JAYA, EMBLEM),
    (IMMORTAL, PUBLIC_ZONES),
    (PARAGON, PLAYS),
    (SQUEE, ALTERNATIVE_COST),
    (GISA_AND_GERALF, ZOMBIE_CAST),
    (DANITHA, EQUIPMENT_CAST),
];
