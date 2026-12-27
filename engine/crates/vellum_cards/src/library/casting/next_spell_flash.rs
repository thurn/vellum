//! Rules-library scenarios for "the next [kind of] spell you cast this turn can be cast as though
//! it had flash" ([CR 601.3b]): the permission lasts until a spell of that kind is cast
//! ([CR 611.2f]), and what else the card says goes to that one spell.
//!
//! The spells are cast in another player's turn or in combat, when only an instant could be cast
//! otherwise. Their caster keeps a Lightning Bolt to be able to cast, because a player who can
//! only pass may not be asked.
//!
//! [CR 601.3b]: https://yawgatog.com/resources/magic-rules/#R6013b
//! [CR 611.2f]: https://yawgatog.com/resources/magic-rules/#R6112f

use vellum_engine::state::CounterKind;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const QUICKEN: &str = names::QUICKEN;
const SUMMONING: &str = names::SAVAGE_SUMMONING;
/// An instant for {R}.
const BOLT: &str = names::LIGHTNING_BOLT;
/// A sorcery for {2}{U}.
const DIVINATION: &str = names::DIVINATION;
/// A 2/2 for {1}{G}.
const BEARS: &str = props::GREEN_CREATURE.card;
const COUNTER: &str = props::INSTANT.card;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;

/// Whether `player`, who has priority, is offered a cast of `card` from their hand.
const fn may_cast(player: Player, card: &'static str, available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: player.seat(),
        zone: Zone::Hand,
        card,
        available,
    })
}

const SORCERY: &[Scenario] = &[
    Scenario::new("Quicken lets a sorcery be cast in the opponent's turn")
        .interaction(&[BOLT, DIVINATION])
        .hand(P1, &[QUICKEN, DIVINATION, BOLT])
        .battlefield(P1, &[MOUNTAIN, ISLAND, ISLAND, ISLAND, ISLAND])
        .library(P1, &[ISLAND; 5])
        .actions(&[
            may_cast(THEM, DIVINATION, false),
            THEM.casts(QUICKEN),
            Resolve,
            THEM.has(Zone::Hand, ISLAND, 1),
            ME.passes(),
            may_cast(THEM, DIVINATION, true),
            THEM.casts(DIVINATION),
            Resolve,
            THEM.has(Zone::Hand, ISLAND, 3),
        ]),
    // "This sets up a rule that is true for you until the turn ends or until you cast a sorcery
    // card" (Quicken's ruling).
    Scenario::new("An instant does not use up Quicken, and the first sorcery does")
        .interaction(&[BOLT, DIVINATION])
        .hand(P0, &[QUICKEN, BOLT, BOLT, DIVINATION, DIVINATION])
        .battlefield(
            P0,
            &[
                MOUNTAIN, MOUNTAIN, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
            ],
        )
        .library(P0, &[ISLAND; 5])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.casts(QUICKEN),
            Resolve,
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            ME.casts(DIVINATION),
            Resolve,
            ME.has(Zone::Hand, ISLAND, 3),
            may_cast(ME, DIVINATION, false),
        ]),
    // "If you cast multiple Quickens on the same turn, they'll all apply to the very next sorcery
    // spell you cast" (Quicken's ruling).
    Scenario::new("Two Quickens both apply to the one next sorcery")
        .interaction(&[BOLT, DIVINATION])
        .hand(P0, &[QUICKEN, QUICKEN, DIVINATION, DIVINATION, BOLT])
        .battlefield(
            P0,
            &[
                MOUNTAIN, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
            ],
        )
        .library(P0, &[ISLAND; 6])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.casts(QUICKEN),
            Resolve,
            ME.casts(QUICKEN),
            Resolve,
            ME.casts(DIVINATION),
            Resolve,
            ME.has(Zone::Hand, ISLAND, 4),
            may_cast(ME, DIVINATION, false),
        ]),
];

const CREATURE: &[Scenario] = &[
    Scenario::new("Savage Summoning's creature has flash, can't be countered and gets a counter")
        .interaction(&[BOLT])
        .hand(P0, &[COUNTER])
        .battlefield(P0, &[ISLAND; 2])
        .hand(P1, &[SUMMONING, BEARS, BEARS, BOLT])
        .battlefield(P1, &[FOREST, FOREST, FOREST, FOREST, FOREST, MOUNTAIN])
        .actions(&[
            may_cast(THEM, BEARS, false),
            THEM.casts(SUMMONING),
            Resolve,
            ME.passes(),
            THEM.casts(BEARS),
            THEM.passes(),
            ME.casts(COUNTER),
            Resolve,
            stack(1),
            Resolve,
            THEM.counters(BEARS, CounterKind::PlusOne, 1),
            THEM.pt(BEARS, 3, 3),
            ME.passes(),
            may_cast(THEM, BEARS, false),
        ]),
    // "If you cast multiple Savage Summonings in succession, they'll apply to the next creature
    // spell you cast. That creature will enter the battlefield with that many additional +1/+1
    // counters on it" (Savage Summoning's ruling).
    Scenario::new("Two Savage Summonings give the next creature two counters")
        .interaction(&[BOLT])
        .hand(P0, &[SUMMONING, SUMMONING, BEARS, BOLT])
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST, MOUNTAIN])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.casts(SUMMONING),
            Resolve,
            ME.casts(SUMMONING),
            Resolve,
            ME.casts(BEARS),
            Resolve,
            ME.counters(BEARS, CounterKind::PlusOne, 2),
            ME.pt(BEARS, 4, 4),
        ]),
    // "It applies to the next creature card you cast that turn, even if you cast it at a time when
    // you normally could cast a creature" (Savage Summoning's ruling).
    Scenario::new("A creature cast in its caster's main phase uses up Savage Summoning")
        .hand(P0, &[SUMMONING, BEARS])
        .battlefield(P0, &[FOREST; 3])
        .actions(&[
            ME.casts(SUMMONING),
            Resolve,
            ME.casts(BEARS),
            Resolve,
            ME.counters(BEARS, CounterKind::PlusOne, 1),
        ]),
];

/// The scenarios for each card that gives the next spell flash.
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(QUICKEN, SORCERY), (SUMMONING, CREATURE)];
