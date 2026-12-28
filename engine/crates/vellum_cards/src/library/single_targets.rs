//! "If it has a single target" ([`vellum_card::Condition::HasSingleTarget`]), that target
//! changed to one object ([CR 115.7a](https://yawgatog.com/resources/magic-rules/#R1157a)), and
//! what happens to the only creature that a spell targets
//! ([`vellum_card::Objects::TriggeringSpellTarget`]).

use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const CAPTURED: &str = names::CAPTURED_BY_THE_CONSULATE;
const SAMBAR: &str = props::VANILLA.card;
const BEARS: &str = props::GREEN_CREATURE.card;
const BOLT: &str = names::LIGHTNING_BOLT;
const DISENCHANT: &str = names::DISENCHANT;
const SEEDS: &str = names::SEEDS_OF_STRENGTH;
const GROWTH: &str = names::GIANT_GROWTH;
const LOKI: &str = names::LOKI_GOD_OF_LIES;
const TERROR: &str = names::TERROR;
const THOPTER: &str = names::ORNITHOPTER;

/// P0 can cast Captured by the Consulate at the one creature P1 controls.
const READY: Scenario = Scenario::new("ready").hand(P0, &[CAPTURED]).battlefield(
    P0,
    &[
        names::PLAINS,
        names::PLAINS,
        names::PLAINS,
        names::PLAINS,
        SAMBAR,
    ],
);

/// [`READY`] with an instant P0 could cast, so that each player gets priority at every step.
const WATCHFUL: Scenario = READY.hand(P0, &[CAPTURED, BOLT]).battlefield(
    P0,
    &[
        names::PLAINS,
        names::PLAINS,
        names::PLAINS,
        names::PLAINS,
        names::MOUNTAIN,
        SAMBAR,
    ],
);

/// The last two: a spell that chose one creature for each of three targets has three, and a target
/// that can't become the enchanted creature stays as it was.
const CHANGED: &[Scenario] = &[
    READY
        .titled("Captured by the Consulate turns a spell on the creature it enchants")
        .interaction(&[BOLT])
        .battlefield(P1, &[names::MOUNTAIN, BEARS])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.casts(CAPTURED),
            Resolve,
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets(SAMBAR),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            ME.controls(SAMBAR, 1),
        ]),
    READY
        .titled("Captured by the Consulate changes a target that is a player")
        .interaction(&[BOLT])
        .battlefield(P1, &[names::MOUNTAIN, BEARS])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.casts(CAPTURED),
            Resolve,
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            Resolve,
            ME.life(20),
            THEM.has(Zone::Graveyard, BEARS, 1),
        ]),
    WATCHFUL
        .titled("A spell with one creature chosen for each of its targets has several")
        .interaction(&[SEEDS, BOLT])
        .battlefield(P1, &[names::FOREST, names::PLAINS, BEARS])
        .hand(P1, &[SEEDS])
        .actions(&[
            ME.casts(CAPTURED),
            Resolve,
            ME.passes(),
            THEM.casts(SEEDS),
            THEM.targets(SAMBAR),
            THEM.targets(SAMBAR),
            THEM.targets(SAMBAR),
            Resolve,
            ME.pt(SAMBAR, 5, 4),
            THEM.pt(BEARS, 2, 2),
        ]),
    READY
        .titled("Captured by the Consulate leaves a target it can't legally change")
        .interaction(&[TERROR])
        .battlefield(P1, &[names::SWAMP, names::SWAMP, THOPTER])
        .hand(P1, &[TERROR])
        .actions(&[
            ME.casts(CAPTURED),
            Resolve,
            ME.passes(),
            THEM.casts(TERROR),
            Resolve,
            ME.has(Zone::Graveyard, SAMBAR, 1),
            THEM.controls(THOPTER, 1),
        ]),
];

/// P1 is asked for attackers in their combat only if some creature of theirs can attack.
const HELD: &[Scenario] = &[READY
    .titled("The creature Captured by the Consulate enchants can't attack")
    .battlefield(P1, &[BEARS])
    .library(P1, &[names::ISLAND; 2])
    .actions(&[
        ME.casts(CAPTURED),
        Resolve,
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.done_attacking(),
        advance_to(2, TurnStep::PostcombatMain),
        ME.life(20),
        THEM.tapped(BEARS, 0),
    ])];

/// Once the Aura has left, "enchanted creature" is the one it last enchanted
/// ([CR 608.2h](https://yawgatog.com/resources/magic-rules/#R6082h)): "the effect uses the object's
/// last known information."
const AURA_GONE: &[Scenario] = &[WATCHFUL
    .titled("Captured by the Consulate changes the target after it has left")
    .interaction(&[BOLT, DISENCHANT])
    .battlefield(P1, &[names::MOUNTAIN, names::PLAINS, names::PLAINS, BEARS])
    .hand(P1, &[BOLT, DISENCHANT])
    .actions(&[
        ME.casts(CAPTURED),
        Resolve,
        ME.passes(),
        THEM.casts(BOLT),
        THEM.targets(SAMBAR),
        THEM.casts(DISENCHANT),
        Resolve,
        Resolve,
        Resolve,
        Resolve,
        THEM.has(Zone::Graveyard, BEARS, 1),
        ME.controls(SAMBAR, 1),
        ME.has(Zone::Graveyard, CAPTURED, 1),
    ])];

/// [`LOKI`], a Forest and a Plains, with Giant Growth and Seeds of Strength to cast.
const LOKI_READY: Scenario = Scenario::new("loki")
    .battlefield(P0, &[LOKI, names::FOREST, names::PLAINS])
    .hand(P0, &[GROWTH, SEEDS]);

/// "Whenever you cast a spell that targets only a single creature, gain control of that creature".
/// A spell that chose one creature for each of several targets targets only that creature
/// ([CR 115.9c]): "If that number is one (even if the spell or ability targets that object or player
/// multiple times), the current state of that spell or ability's target is checked".
///
/// [CR 115.9c]: https://yawgatog.com/resources/magic-rules/#R1159c
const TAKEN: &[Scenario] = &[
    LOKI_READY
        .titled("on your turn Loki takes the creature untapped, and it can attack")
        .interaction(&[GROWTH, SEEDS])
        .permanents(P1, &[Permanent::new(BEARS).tapped()])
        .actions(&[
            ME.casts(GROWTH),
            ME.targets(BEARS),
            Resolve,
            ME.controls(BEARS, 1),
            ME.tapped(BEARS, 0),
            Resolve,
            ME.pt(BEARS, 5, 5),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
        ]),
    LOKI_READY
        .titled("on another player's turn the creature Loki takes stays tapped")
        .at(2, P1, TurnStep::PrecombatMain)
        .interaction(&[GROWTH, SEEDS])
        .permanents(P1, &[Permanent::new(BEARS).tapped()])
        .actions(&[
            ME.casts(GROWTH),
            ME.targets(BEARS),
            Resolve,
            ME.controls(BEARS, 1),
            ME.tapped(BEARS, 1),
        ]),
    LOKI_READY
        .titled("Loki takes the one creature that a spell targets three times")
        .interaction(&[GROWTH, SEEDS])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(SEEDS),
            ME.targets(BEARS),
            ME.targets(BEARS),
            ME.targets(BEARS),
            stack(2),
            Resolve,
            ME.controls(BEARS, 1),
        ]),
    LOKI_READY
        .titled("a spell that targets two creatures does not trigger Loki")
        .interaction(&[GROWTH, SEEDS])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(SEEDS),
            ME.targets(BEARS),
            ME.targets(LOKI),
            ME.targets(BEARS),
            stack(1),
            Resolve,
            THEM.controls(BEARS, 1),
        ]),
    LOKI_READY
        .titled("Loki takes nothing once the creature has died")
        .interaction(&[GROWTH, SEEDS, BOLT])
        .battlefield(P1, &[BEARS, names::MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.casts(GROWTH),
            ME.targets(BEARS),
            THEM.casts(BOLT),
            THEM.targets(BEARS),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            Resolve,
            ME.controls(BEARS, 0),
        ]),
    LOKI_READY
        .titled("the player whose creature Loki took has it back when the turn ends")
        .seats(3)
        .interaction(&[GROWTH, SEEDS])
        .battlefield(P2, &[BEARS])
        .library(P1, &[names::ISLAND; 2])
        .actions(&[
            ME.casts(GROWTH),
            ME.targets(BEARS),
            Resolve,
            ME.controls(BEARS, 1),
            Player(P2).controls(BEARS, 0),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::PrecombatMain),
            Player(P2).controls(BEARS, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (CAPTURED, CHANGED),
    (CAPTURED, HELD),
    (CAPTURED, AURA_GONE),
    (LOKI, TAKEN),
];
