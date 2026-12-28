//! Abilities that watch what players and creatures do for a while: "until your next turn, whenever
//! a creature becomes tapped" (Don't Move), "whenever a creature you control dealt damage this way
//! dies this turn" (Reckless Blaze), "whenever an opponent who controls an artifact named ..."
//! (Wedding Ring), and a Saga that watches spells until your next turn (Nightmares and Daydreams).

use vellum_engine::card::ManaColor;
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use super::multiplayer::{ADELINE, POD, REKI, URZA};
use crate::names;

const DONT_MOVE: &str = names::DONT_MOVE;
const BLAZE: &str = names::RECKLESS_BLAZE;
const RING: &str = names::WEDDING_RING;
const SAGA: &str = names::NIGHTMARES_AND_DAYDREAMS;
/// "{1}, {T}: Tap target artifact, creature, or land."
const ICY: &str = names::ICY_MANIPULATOR;
/// "Exile target creature you control, then return that card to the battlefield under your control."
const CLOUDSHIFT: &str = names::CLOUDSHIFT;
/// "Exile target nontoken permanent, then return it to the battlefield under its owner's control."
const FLICKER: &str = names::FLICKER;
const TREASON: &str = names::ACT_OF_TREASON;
const BOLT: &str = names::LIGHTNING_BOLT;
const MURDER: &str = names::MURDER;
const DIVINATION: &str = names::DIVINATION;
/// An instant: "You gain 7 life."
const MERCY: &str = names::ANGELS_MERCY;
const GIANT: &str = names::HILL_GIANT;
const BEARS: &str = names::GRIZZLY_BEARS;
const WALL: &str = names::ANGELIC_WALL;
/// A 5/9, which lives through 5 damage.
const TOWERSHELL: &str = names::MEANDERING_TOWERSHELL;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;

const STILL: Scenario = Scenario::setup()
    .battlefield(
        P0,
        &[
            PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, ICY,
        ],
    )
    .library(P0, &[PLAINS; 3])
    .library(P1, &[PLAINS; 3]);

/// Don't Move destroys the creatures that are tapped as it resolves, and then makes the ability
/// that watches for others ([CR 603.7a]): "Delayed triggered abilities are created during the
/// resolution of spells or abilities, or as the result of a replacement effect being applied."
///
/// [CR 603.7a]: https://yawgatog.com/resources/magic-rules/#R6037a
const TAPS: &[Scenario] = &[
    STILL
        .titled("Don't Move destroys a survivor that becomes tapped later")
        .interaction(&[ICY, WALL])
        .hand(P0, &[DONT_MOVE])
        .permanents(P1, &[Permanent::new(GIANT).tapped(), Permanent::new(WALL)])
        .actions(&[
            ME.casts(DONT_MOVE),
            Resolve,
            stack(0),
            THEM.controls(GIANT, 0),
            THEM.controls(WALL, 1),
            ME.activates(ICY, 0),
            ME.targets(WALL),
            Resolve,
            stack(1),
            Resolve,
            THEM.controls(WALL, 0),
        ]),
    STILL
        .titled("Don't Move destroys a creature that attacks on the opponent's turn")
        .battlefield(P0, &[PLAINS; 5])
        .hand(P0, &[DONT_MOVE])
        .battlefield(P1, &[GIANT])
        .actions(&[
            ME.casts(DONT_MOVE),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(GIANT),
            stack(1),
            Resolve,
            THEM.controls(GIANT, 0),
            ME.life(20),
        ]),
    STILL
        .titled("Don't Move stops watching as its controller's next turn begins")
        .interaction(&[ICY, WALL])
        .hand(P0, &[DONT_MOVE])
        .battlefield(P1, &[WALL])
        .actions(&[
            ME.casts(DONT_MOVE),
            Resolve,
            advance_to(3, TurnStep::PrecombatMain),
            ME.activates(ICY, 0),
            ME.targets(WALL),
            Resolve,
            stack(0),
            THEM.controls(WALL, 1),
        ]),
    STILL
        .titled("a creature that left and returned is not the one Don't Move saw become tapped")
        .interaction(&[ICY, CLOUDSHIFT])
        .hand(P0, &[DONT_MOVE, CLOUDSHIFT])
        .battlefield(
            P0,
            &[
                PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, ICY, BEARS,
            ],
        )
        .actions(&[
            ME.casts(DONT_MOVE),
            Resolve,
            ME.activates(ICY, 0),
            ME.targets(BEARS),
            Resolve,
            stack(1),
            ME.casts(CLOUDSHIFT),
            Resolve,
            Resolve,
            stack(0),
            ME.controls(BEARS, 1),
        ]),
    STILL
        .titled("Don't Move watches a creature whose controller changed")
        .interaction(&[ICY, TREASON])
        .battlefield(
            P0,
            &[
                PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, MOUNTAIN, MOUNTAIN, MOUNTAIN, ICY,
            ],
        )
        .hand(P0, &[DONT_MOVE, TREASON])
        .battlefield(P1, &[GIANT])
        .actions(&[
            ME.casts(DONT_MOVE),
            Resolve,
            ME.casts(TREASON),
            Resolve,
            ME.controls(GIANT, 1),
            ME.activates(ICY, 0),
            ME.targets(GIANT),
            Resolve,
            stack(1),
            Resolve,
            ME.controls(GIANT, 0),
            THEM.has(Zone::Graveyard, GIANT, 1),
        ]),
];

const BURNING: Scenario = Scenario::setup().battlefield(
    P0,
    &[
        MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
        SWAMP, SWAMP, SWAMP, PLAINS,
    ],
);

/// Reckless Blaze's ability triggers for each creature the spell dealt damage to, and asks who
/// controls that creature as it dies ([CR 603.10a]): "Some zone-change triggers look back in time."
///
/// [CR 603.10a]: https://yawgatog.com/resources/magic-rules/#R60310a
const DAMAGED: &[Scenario] = &[
    BURNING
        .titled("Reckless Blaze adds one red mana for each of your creatures that dies at once")
        .battlefield(
            P0,
            &[
                MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, BEARS, GIANT,
            ],
        )
        .battlefield(P1, &[BEARS])
        .hand(P0, &[BLAZE])
        .actions(&[
            ME.casts(BLAZE),
            Resolve,
            THEM.controls(BEARS, 0),
            ME.chooses(DecisionKind::TriggerOrder, BLAZE),
            stack(2),
            Resolve,
            Resolve,
            ME.mana(ManaColor::Red, 2),
        ]),
    BURNING
        .titled("Reckless Blaze watches a creature that lived through its damage")
        .interaction(&[TOWERSHELL, BOLT])
        .battlefield(
            P0,
            &[
                MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
                MOUNTAIN, SWAMP, SWAMP, SWAMP, PLAINS, TOWERSHELL,
            ],
        )
        .hand(P0, &[BLAZE, BOLT, BOLT])
        .actions(&[
            ME.casts(BLAZE),
            Resolve,
            stack(0),
            ME.casts(BOLT),
            ME.targets(TOWERSHELL),
            Resolve,
            ME.casts(BOLT),
            ME.targets(TOWERSHELL),
            Resolve,
            ME.controls(TOWERSHELL, 0),
            stack(1),
            Resolve,
            ME.mana(ManaColor::Red, 1),
        ]),
    BURNING
        .titled("Reckless Blaze counts a creature you control only as it dies")
        .interaction(&[TOWERSHELL, TREASON, MURDER])
        .battlefield(P1, &[TOWERSHELL])
        .hand(P0, &[BLAZE, TREASON, MURDER])
        .actions(&[
            ME.casts(BLAZE),
            Resolve,
            ME.casts(TREASON),
            Resolve,
            ME.controls(TOWERSHELL, 1),
            ME.casts(MURDER),
            Resolve,
            stack(1),
            Resolve,
            ME.mana(ManaColor::Red, 1),
        ]),
    BURNING
        .titled("Reckless Blaze ignores an opponent's creature that dies later")
        .interaction(&[TOWERSHELL, MURDER])
        .battlefield(P1, &[TOWERSHELL])
        .hand(P0, &[BLAZE, MURDER])
        .actions(&[
            ME.casts(BLAZE),
            Resolve,
            ME.casts(MURDER),
            Resolve,
            THEM.controls(TOWERSHELL, 0),
            stack(0),
        ]),
    BURNING
        .titled("a creature that left and returned was not dealt damage by Reckless Blaze")
        .interaction(&[TOWERSHELL, CLOUDSHIFT, MURDER])
        .battlefield(
            P0,
            &[
                MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
                MOUNTAIN, SWAMP, SWAMP, SWAMP, PLAINS, TOWERSHELL,
            ],
        )
        .hand(P0, &[BLAZE, CLOUDSHIFT, MURDER])
        .actions(&[
            ME.casts(BLAZE),
            Resolve,
            ME.casts(CLOUDSHIFT),
            Resolve,
            ME.casts(MURDER),
            Resolve,
            ME.controls(TOWERSHELL, 0),
            stack(0),
        ]),
];

/// Wedding Ring's second and third abilities ask, as the event happens, whether the opponent
/// controls an artifact with the name and whether it is that opponent's turn.
const RINGS: &[Scenario] = &[
    Scenario::new("Wedding Ring gives an opponent a copy, whose draws and life its owner shares")
        .interaction(&[MERCY])
        .battlefield(P0, &[PLAINS; 4])
        .hand(P0, &[RING])
        .library(P0, &[PLAINS; 3])
        .battlefield(P1, &[PLAINS; 8])
        .hand(P1, &[MERCY, MERCY])
        .library(P1, &[PLAINS; 3])
        .actions(&[
            ME.casts(RING),
            Resolve,
            Resolve,
            ME.controls(RING, 1),
            THEM.controls(RING, 1),
            // It is not that opponent's turn.
            ME.passes(),
            THEM.casts(MERCY),
            Resolve,
            stack(0),
            ME.life(20),
            advance_to(2, TurnStep::Draw),
            stack(1),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(MERCY),
            Resolve,
            stack(1),
            Resolve,
            ME.life(27),
            THEM.life(34),
        ]),
    Scenario::new("a Wedding Ring that was not cast gives no copy")
        .interaction(&[FLICKER])
        .battlefield(P0, &[PLAINS, PLAINS, RING])
        .hand(P0, &[FLICKER])
        .actions(&[
            ME.casts(FLICKER),
            ME.targets(RING),
            Resolve,
            ME.controls(RING, 1),
            stack(0),
            THEM.controls(RING, 0),
        ]),
];

/// With three players only the opponent who has a Wedding Ring sets it off.
pub(super) const RING_OF_ONE_OPPONENT: &[Scenario] = &[POD
    .titled("Wedding Ring ignores the opponent who controls none")
    .interaction(&[ADELINE, URZA, REKI])
    .battlefield(P0, &[PLAINS; 4])
    .hand(P0, &[RING])
    .library(P0, &[PLAINS; 3])
    .library(P1, &[ISLAND; 3])
    .library(P2, &[ISLAND; 3])
    .actions(&[
        Player(P0).casts(RING),
        Resolve,
        Player(P0).targets_player(Player(P1)),
        Resolve,
        Player(P1).controls(RING, 1),
        Player(P2).controls(RING, 0),
        advance_to(2, TurnStep::Draw),
        stack(1),
        Resolve,
        Player(P0).has_cards(Zone::Hand, 1),
        advance_to(3, TurnStep::Draw),
        stack(0),
        Player(P0).has_cards(Zone::Hand, 1),
        Player(P1).has_cards(Zone::Hand, 1),
    ])];

const DREAMING: Scenario = Scenario::setup()
    .library(P0, &[ISLAND; 6])
    .at(1, P0, TurnStep::Upkeep);

/// Nightmares and Daydreams compares each graveyard with twenty on its own.
const DREAMS: &[Scenario] = &[
    DREAMING
        .titled("twenty cards in one opponent's graveyard have the Saga draw three")
        .permanents(P0, &[Permanent::new(SAGA).counters(CounterKind::Lore, 3)])
        .graveyard(P1, &[ISLAND; 20])
        .actions(&[
            advance_to(1, TurnStep::PrecombatMain),
            stack(1),
            Resolve,
            ME.has_cards(Zone::Hand, 3),
        ]),
    DREAMING
        .titled("nineteen cards in each graveyard have the Saga draw one")
        .permanents(P0, &[Permanent::new(SAGA).counters(CounterKind::Lore, 3)])
        .graveyard(P0, &[ISLAND; 18])
        .graveyard(P1, &[ISLAND; 19])
        .actions(&[
            advance_to(1, TurnStep::PrecombatMain),
            stack(1),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new(
        "the Saga's ability mills the spell's mana value, for a target chosen as it triggers",
    )
    .interaction(&[DIVINATION])
    .battlefield(P0, &[ISLAND; 6])
    .hand(P0, &[SAGA, DIVINATION])
    .library(P0, &[ISLAND; 3])
    .library(P1, &[ISLAND; 5])
    .actions(&[
        ME.casts(SAGA),
        Resolve,
        Resolve,
        ME.casts(DIVINATION),
        ME.targets_player(THEM),
        stack(2),
        Resolve,
        THEM.has_cards(Zone::Graveyard, 3),
        ME.has_cards(Zone::Hand, 0),
    ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as that card's
/// ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (DONT_MOVE, TAPS),
    (BLAZE, DAMAGED),
    (RING, RINGS),
    (RING, RING_OF_ONE_OPPONENT),
    (SAGA, DREAMS),
];
