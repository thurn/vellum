//! Permanents that share a name with another ([CR 201.2a]), creatures counted by who controlled
//! them before they moved ([CR 608.2h]), and creatures that entered or were cast from exile
//! ([CR 603.2c]).
//!
//! [CR 201.2a]: https://yawgatog.com/resources/magic-rules/#R2012a
//! [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
//! [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h

use vellum_engine::card::{Castings, FaceIx};
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{Action, GameFormat, P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const YENNA: &str = names::YENNA_REDTOOTH_REGENT;
const FOLLY: &str = names::THE_APPRENTICES_FOLLY;
const PARTY: &str = names::FAERIE_SLUMBER_PARTY;
const JOURNEY: &str = names::EXTRAORDINARY_JOURNEY;
const ANTHEM: &str = names::GLORIOUS_ANTHEM;
const STRENGTH: &str = names::HOLY_STRENGTH;
const ROOM: &str = names::GRAND_ENTRYWAY_ELEGANT_ROTUNDA;
const STEAL: &str = names::CONTROL_MAGIC;
const BLINK: &str = names::MOMENTARY_BLINK;
const ISLAND: &str = names::ISLAND;
const PLAINS: &str = names::PLAINS;
const MOUNTAIN: &str = names::MOUNTAIN;
const BEARS: &str = names::GRIZZLY_BEARS;
const WALL: &str = names::WALL_OF_FIRE;
const GROUND: &str = props::VANILLA.card;
const FAERIE: &str = "Faerie Token";

/// "Target enchantment you control that doesn't have the same name as another permanent you
/// control".
pub const NAME_OF_YOUR_OWN: &[Scenario] = &[
    Scenario::new("Yenna copies an enchantment with a name of its own")
        .interaction(&[ANTHEM])
        .battlefield(P0, &[YENNA, ANTHEM, PLAINS, PLAINS])
        .battlefield(P1, &[ANTHEM])
        .actions(&[
            ME.activates(YENNA, 0),
            Resolve,
            ME.controls(ANTHEM, 2),
            ME.pt(YENNA, 6, 6),
            // The token is no Aura.
            ME.tapped(YENNA, 1),
        ]),
    Scenario::new("Yenna can't target either of two enchantments with one name")
        .interaction(&[ANTHEM])
        // The Plains to play keeps player 0 at a decision.
        .hand(P0, &[PLAINS])
        .battlefield(P0, &[YENNA, ANTHEM, ANTHEM, PLAINS, PLAINS])
        .actions(&[ME.can_activate(YENNA, false)]),
];

/// "If the token is an Aura, untap Yenna, then scry 2." The Aura it copied then shares its name
/// with the token, so neither can be copied again.
pub const AURA_COPIED: &[Scenario] = &[Scenario::new("Yenna untaps after she copies an Aura")
    .interaction(&[STRENGTH])
    .battlefield(P0, &[YENNA, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
    .hand(P0, &[STRENGTH])
    .library(P0, &[ISLAND; 3])
    .actions(&[
        ME.casts(STRENGTH),
        Resolve,
        ME.activates(YENNA, 0),
        Resolve,
        ME.done_picking(),
        ME.controls(STRENGTH, 2),
        ME.pt(YENNA, 6, 8),
        ME.tapped(YENNA, 0),
    ])];

/// "Create a token that's a copy of" an Aura with nothing to enchant creates none ([CR 303.4g]), so
/// nothing untaps Yenna. The Animate Dead that has returned a creature keeps enchanting it, but
/// a new one enchants a creature card in a graveyard, and no graveyard has one.
///
/// [CR 303.4g]: https://yawgatog.com/resources/magic-rules/#R3034g
pub const AURA_NOT_CREATED: &[Scenario] =
    &[
        Scenario::new("Yenna stays tapped when the Aura token has nothing to enchant")
            .interaction(&[names::ANIMATE_DEAD])
            .battlefield(P0, &[YENNA, names::SWAMP, names::SWAMP, PLAINS, PLAINS])
            .hand(P0, &[names::ANIMATE_DEAD])
            .graveyard(P0, &[BEARS])
            .actions(&[
                ME.casts(names::ANIMATE_DEAD),
                Resolve,
                Resolve,
                ME.controls(BEARS, 1),
                ME.activates(YENNA, 0),
                Resolve,
                ME.controls(names::ANIMATE_DEAD, 1),
                ME.tapped(YENNA, 1),
                stack(0),
            ]),
    ];

/// A Room has the name of each unlocked half, so two copies of one Room with different doors
/// unlocked have no name in common. Neither oracle compares both names of a Room with both doors
/// unlocked, so `vellum_rules_tests`' `rooms` module holds that it shares a name with either.
pub const ROOMS: &[Scenario] =
    &[
        Scenario::new("two Rooms with different doors unlocked have different names")
            .interaction(&[ROOM])
            .hand(P0, &[PLAINS])
            .permanents(
                P0,
                &[
                    Permanent::new(YENNA),
                    Permanent::new(ROOM).doors(true, false),
                    Permanent::new(ROOM).doors(false, true),
                    Permanent::new(PLAINS),
                    Permanent::new(PLAINS),
                ],
            )
            .actions(&[ME.can_activate(YENNA, true)]),
    ];

/// "Target nontoken creature you control that doesn't have the same name as a token you control",
/// asked again by the second chapter, and "Sacrifice all Reflections you control."
pub const NO_TOKENS_NAME: &[Scenario] = &[Scenario::new(
    "The Apprentice's Folly can't copy one creature twice, and sacrifices the copy",
)
.interaction(&[WALL])
.battlefield(P0, &[WALL, ISLAND, ISLAND, MOUNTAIN, MOUNTAIN])
.hand(P0, &[FOLLY])
.library(P0, &[ISLAND, ISLAND, ISLAND])
.library(P1, &[ISLAND, ISLAND, ISLAND])
.actions(&[
    ME.casts(FOLLY),
    Resolve,
    Resolve,
    ME.controls(WALL, 2),
    // The Wall shares its name with the token, so chapter II has no target.
    advance_to(3, TurnStep::PrecombatMain),
    ME.controls(WALL, 2),
    stack(0),
    advance_to(5, TurnStep::PrecombatMain),
    Resolve,
    ME.controls(WALL, 1),
    ME.controls(FOLLY, 0),
])];

/// Player 0 can cast Faerie Slumber Party.
const PARTYING: Scenario = Scenario::setup()
    .hand(P0, &[PARTY])
    .battlefield(P0, &[ISLAND; 6])
    .battlefield(P1, &[GROUND]);

/// "For each opponent who controlled a creature returned this way".
pub const WHO_CONTROLLED_ONE: &[Scenario] = &[
    PARTYING
        .titled("Faerie Slumber Party counts an opponent with two creatures once")
        .battlefield(P0, &[BEARS, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[GROUND, BEARS])
        .actions(&[
            ME.casts(PARTY),
            Resolve,
            ME.has(Zone::Hand, BEARS, 1),
            THEM.has(Zone::Hand, GROUND, 1),
            THEM.has(Zone::Hand, BEARS, 1),
            ME.controls(FAERIE, 2),
        ]),
    PARTYING
        .titled("your own creatures make no tokens for Faerie Slumber Party")
        .battlefield(P0, &[BEARS, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[ISLAND])
        .actions(&[
            ME.casts(PARTY),
            Resolve,
            ME.has(Zone::Hand, BEARS, 1),
            ME.controls(FAERIE, 0),
        ]),
    PARTYING
        .titled("a creature you stole counts for you and not for its owner")
        .interaction(&[STEAL])
        .hand(P0, &[STEAL, PARTY])
        .battlefield(P0, &[ISLAND; 10])
        .actions(&[
            ME.casts(STEAL),
            Resolve,
            ME.controls(GROUND, 1),
            ME.casts(PARTY),
            Resolve,
            THEM.has(Zone::Hand, GROUND, 1),
            ME.controls(FAERIE, 0),
        ]),
    PARTYING
        .titled("a creature of yours that an opponent stole counts for the thief")
        .interaction(&[STEAL])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[GROUND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND],
        )
        .battlefield(P1, &[ISLAND; 4])
        .hand(P1, &[STEAL])
        .actions(&[
            THEM.casts(STEAL),
            Resolve,
            THEM.controls(GROUND, 1),
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts(PARTY),
            Resolve,
            ME.has(Zone::Hand, GROUND, 1),
            ME.controls(FAERIE, 2),
        ]),
    PARTYING
        .titled("a token creature returned this way counts for its controller")
        .interaction(&[names::HOP_TO_IT])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P1, &[PLAINS; 3])
        .hand(P1, &[names::HOP_TO_IT])
        .actions(&[
            THEM.casts(names::HOP_TO_IT),
            Resolve,
            THEM.controls("Rabbit Token", 3),
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts(PARTY),
            Resolve,
            THEM.controls("Rabbit Token", 0),
            ME.controls(FAERIE, 2),
        ]),
];

/// Three players: each opponent counts for themselves. Neither oracle leaves out a commander that
/// its owner puts into the command zone instead, so `tests/commander_returned.rs` holds that.
const POD: Scenario = PARTYING
    .seats(3)
    .format(GameFormat::Commander)
    .at(1, P0, TurnStep::PrecombatMain)
    .command_zone(P0, &[BEARS])
    .command_zone(P2, &[BEARS])
    .library(P0, &[PLAINS; 2])
    .library(P1, &[PLAINS; 2])
    .library(P2, &[PLAINS; 2]);

pub const OF_SEVERAL_OPPONENTS: &[Scenario] = &[POD
    .titled("Faerie Slumber Party makes two tokens for each of two opponents")
    .command_zone(P1, &[BEARS])
    .battlefield(P2, &[GROUND])
    .actions(&[
        Player(P0).casts(PARTY),
        Resolve,
        Player(P0).controls(FAERIE, 4),
    ])];

/// "If one or more of them entered from exile or was cast from exile".
pub const FROM_EXILE: &[Scenario] = &[
    Scenario::new("Extraordinary Journey draws as its exiled creature is cast by its owner")
        .hand(P0, &[JOURNEY])
        .battlefield(P0, &[ISLAND; 4])
        .battlefield(P1, &[BEARS, names::FOREST, names::FOREST])
        .library(P0, &[PLAINS, PLAINS])
        .library(P1, &[PLAINS, PLAINS])
        .actions(&[
            ME.casts(JOURNEY),
            ME.x(1),
            Resolve,
            ME.target_count(1),
            Resolve,
            THEM.has(Zone::Exile, BEARS, 1),
            ME.has_cards(Zone::Hand, 0),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(BEARS),
            Resolve,
            THEM.controls(BEARS, 1),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("a creature from a hand doesn't use up Extraordinary Journey's one draw")
        .interaction(&[BLINK])
        .hand(P0, &[props::GREEN_CREATURE.card, BLINK])
        .battlefield(
            P0,
            &[
                JOURNEY,
                names::FOREST,
                names::FOREST,
                PLAINS,
                PLAINS,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
            ],
        )
        .library(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .actions(&[
            ME.casts(props::GREEN_CREATURE.card),
            Resolve,
            ME.has(Zone::Hand, MOUNTAIN, 0),
            stack(0),
            ME.casts(BLINK),
            Resolve,
            stack(1),
            Resolve,
            ME.has(Zone::Hand, MOUNTAIN, 1),
            // Its flashback returns the creature from exile again, in the same turn.
            Action::Cast {
                player: P0,
                card: BLINK,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            Resolve,
            stack(0),
            ME.controls(props::GREEN_CREATURE.card, 1),
            ME.has(Zone::Hand, MOUNTAIN, 1),
        ]),
    Scenario::new("Extraordinary Journey with X of 0 exiles nothing")
        .hand(P0, &[JOURNEY])
        .battlefield(P0, &[ISLAND, ISLAND])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(JOURNEY),
            Resolve,
            THEM.controls(BEARS, 1),
            ME.controls(JOURNEY, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (YENNA, NAME_OF_YOUR_OWN),
    (YENNA, AURA_COPIED),
    (YENNA, AURA_NOT_CREATED),
    (YENNA, ROOMS),
    (FOLLY, NO_TOKENS_NAME),
    (PARTY, WHO_CONTROLLED_ONE),
    (PARTY, OF_SEVERAL_OPPONENTS),
    (JOURNEY, FROM_EXILE),
];
