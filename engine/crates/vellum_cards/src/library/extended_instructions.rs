//! Instructions that do a little more than an earlier one: a reveal until two cards are
//! accepted, a search whose found card's mana value says where it goes, one target for each
//! player, and any number of permanent cards put from a hand at once.

use vellum_card::{CounterKind, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, stack};

use crate::{names, props};

const SEEKER: &str = names::SKYSERPENT_SEEKER;
const PATHMAKER: &str = names::GUIDELIGHT_PATHMAKER;
const JUNKER: &str = names::DEMONIC_JUNKER;
const REDSHIFT: &str = names::REDSHIFT_ROCKETEER_CHIEF;
const BEAR: &str = names::GRIZZLY_BEARS;
const GIANT: &str = names::HILL_GIANT;
const MYR: &str = names::DARKSTEEL_MYR;
const STONE: &str = names::MIND_STONE;
const LITH: &str = names::MANALITH;
const BOLT: &str = names::LIGHTNING_BOLT;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;

/// "Reveal cards from the top of your library until you reveal two land cards. Put those land
/// cards onto the battlefield tapped and the rest on the bottom of your library in a random
/// order" ([CR 701.20a](https://yawgatog.com/resources/magic-rules/#R70120a)): "To reveal a
/// card, show that card to all players for a brief time."
pub const TWO_LANDS: &[Scenario] = &[
    Scenario::new("Skyserpent Seeker puts both revealed lands onto the battlefield tapped")
        .interaction(&[GIANT, BOLT])
        .battlefield(P0, &[SEEKER, FOREST, FOREST, FOREST, FOREST])
        .library(P0, &[BEAR, MOUNTAIN, GIANT, ISLAND, BOLT])
        .actions(&[
            ME.activates(SEEKER, 0),
            Resolve,
            ME.controls(MOUNTAIN, 1),
            ME.tapped(MOUNTAIN, 1),
            ME.controls(ISLAND, 1),
            ME.tapped(ISLAND, 1),
            ME.has(Zone::Library, BEAR, 1),
            ME.has(Zone::Library, GIANT, 1),
            ME.counters(SEEKER, CounterKind::PlusOne, 1),
        ]),
    Scenario::new("Skyserpent Seeker with one land in the library puts that one in")
        .interaction(&[GIANT])
        .battlefield(P0, &[SEEKER, FOREST, FOREST, FOREST, FOREST])
        .library(P0, &[BEAR, MOUNTAIN, GIANT])
        .actions(&[
            ME.activates(SEEKER, 0),
            Resolve,
            ME.controls(MOUNTAIN, 1),
            ME.has(Zone::Library, BEAR, 1),
            ME.has(Zone::Library, GIANT, 1),
            ME.counters(SEEKER, CounterKind::PlusOne, 1),
        ]),
];

/// "Put it onto the battlefield if its mana value is 2 or less. Otherwise, put it into your
/// hand" ([CR 701.23b](https://yawgatog.com/resources/magic-rules/#R70123b)): the player
/// "isn't required to find" the card.
pub const SORTED_BY_MANA_VALUE: &[Scenario] = &[
    Scenario::new("Guidelight Pathmaker puts an artifact of mana value 2 onto the battlefield")
        .interaction(&[STONE, LITH])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[PATHMAKER])
        .library(P0, &[BEAR, STONE, LITH])
        .actions(&[
            ME.casts(PATHMAKER),
            Resolve,
            Resolve,
            ME.yes(),
            ME.picks_up_to(STONE),
            ME.controls(STONE, 1),
            ME.has(Zone::Hand, STONE, 0),
        ]),
    Scenario::new("Guidelight Pathmaker puts an artifact of mana value 3 into the hand")
        .interaction(&[STONE, LITH])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[PATHMAKER])
        .library(P0, &[BEAR, STONE, LITH])
        .actions(&[
            ME.casts(PATHMAKER),
            Resolve,
            Resolve,
            ME.yes(),
            ME.picks_up_to(LITH),
            ME.controls(LITH, 0),
            ME.has(Zone::Hand, LITH, 1),
        ]),
];

/// "For each player, destroy up to one target creature that player controls. If a creature you
/// controlled was destroyed this way" (see CR 601.2c and CR 608.2h: "the effect uses the
/// object's last known information").
pub const ONE_FOR_EACH_PLAYER: &[Scenario] = &[
    Scenario::new("Demonic Junker grows when its controller's creature is destroyed too")
        .interaction(&[GIANT])
        .battlefield(P0, &[BEAR, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[JUNKER])
        .battlefield(P1, &[GIANT])
        .actions(&[
            ME.casts(JUNKER),
            Resolve,
            ME.target_count(2),
            ME.targets(BEAR),
            Resolve,
            ME.has(Zone::Graveyard, BEAR, 1),
            THEM.has(Zone::Graveyard, GIANT, 1),
            ME.counters(JUNKER, CounterKind::PlusOne, 2),
        ]),
    Scenario::new("Demonic Junker stays small when only an opponent loses a creature")
        .interaction(&[MYR, GIANT])
        .battlefield(P0, &[MYR, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[JUNKER])
        .battlefield(P1, &[GIANT])
        .actions(&[
            ME.casts(JUNKER),
            Resolve,
            ME.target_count(2),
            ME.targets(MYR),
            Resolve,
            ME.controls(MYR, 1),
            THEM.has(Zone::Graveyard, GIANT, 1),
            ME.counters(JUNKER, CounterKind::PlusOne, 0),
        ]),
];

/// "Put any number of permanent cards from your hand onto the battlefield", all at once
/// ([CR 101.4](https://yawgatog.com/resources/magic-rules/#R1014)): "Then the actions happen
/// simultaneously."
pub const ANY_NUMBER: &[Scenario] = &[Scenario::new(
    "Redshift, Rocketeer Chief puts two permanent cards from the hand onto the battlefield",
)
.interaction(&[GIANT, BOLT])
.battlefield(
    P0,
    &[
        REDSHIFT, FOREST, FOREST, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
        MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
    ],
)
.hand(P0, &[BEAR, GIANT, BOLT, props::VANILLA.card])
.actions(&[
    ME.activates(REDSHIFT, 1),
    stack(1),
    Resolve,
    ME.picks_up_to(BEAR),
    ME.picks_up_to(GIANT),
    ME.done_picking(),
    ME.controls(BEAR, 1),
    ME.controls(GIANT, 1),
    ME.has(Zone::Hand, BOLT, 1),
    ME.has(Zone::Hand, props::VANILLA.card, 1),
])];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (SEEKER, TWO_LANDS),
    (PATHMAKER, SORTED_BY_MANA_VALUE),
    (JUNKER, ONE_FOR_EACH_PLAYER),
    (REDSHIFT, ANY_NUMBER),
];
