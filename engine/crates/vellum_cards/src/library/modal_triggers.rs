//! Modal triggered abilities ([CR 700.2b]): "The controller of a modal triggered ability chooses
//! the mode(s) as part of putting that ability on the stack. If one of the modes would be
//! illegal (due to an inability to choose legal targets, for example), that mode can’t be
//! chosen. If no mode is chosen, the ability is removed from the stack."
//!
//! [CR 700.2b]: https://yawgatog.com/resources/magic-rules/#R7002b

use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const MOMO: &str = names::MOMO_PLAYFUL_PET;
const BUMI: &str = names::BUMI_KING_OF_THREE_TRIALS;
const ZUKO: &str = names::ZUKO_CONFLICTED;
const CREATURE: &str = props::GREEN_CREATURE.card;
const BOLT: &str = names::LIGHTNING_BOLT;
const LESSON: &str = names::EARTHBENDING_LESSON;

/// `who` chooses the mode printed at `index`, counted from 0.
const fn mode(who: Player, index: u8) -> Action {
    who.answers(DecisionKind::Mode, Pick::Number { n: index as u64 })
}

/// `who` chooses no more modes.
const fn no_more(who: Player) -> Action {
    who.answers(DecisionKind::Mode, Pick::Pass)
}

/// Momo, Playful Pet's "When Momo leaves the battlefield, choose one —": the mode is chosen
/// before anyone may respond, and a mode with no legal target is not offered.
pub const CHOOSE_ONE: &[Scenario] = &[
    Scenario::new("Momo leaves and its controller chooses the counter for a creature")
        .interaction(&[BOLT])
        .battlefield(P0, &[MOMO, CREATURE, names::MOUNTAIN])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(MOMO),
            Resolve,
            mode(ME, 1),
            stack(1),
            Resolve,
            ME.counters(CREATURE, CounterKind::PlusOne, 1),
        ]),
    Scenario::new("Momo leaves with no creature to target and only two modes are offered")
        .interaction(&[BOLT])
        .battlefield(P0, &[MOMO, names::MOUNTAIN])
        .hand(P0, &[BOLT])
        .library(P0, &[names::ISLAND, names::ISLAND])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(MOMO),
            Resolve,
            ME.deciding(DecisionKind::Mode, 2),
            mode(ME, 0),
            stack(1),
            Resolve,
            ME.controls("Food Token", 1),
        ]),
];

/// Bumi enters from its controller's hand with these cards in their graveyard.
const fn bumi_enters(title: &'static str, graveyard: &'static [&'static str]) -> Scenario {
    Scenario::new(title)
        .interaction(&[LESSON])
        .battlefield(P0, &[names::FOREST; 6])
        .hand(P0, &[BUMI])
        .graveyard(P0, graveyard)
}

/// Bumi, King of Three Trials' "choose up to X, where X is the number of Lesson cards in your
/// graveyard —": at most X modes, each once, and with X at 0 nothing is asked and the ability
/// leaves the stack.
pub const UP_TO: &[Scenario] = &[
    bumi_enters(
        "Two Lessons in the graveyard let Bumi's controller choose two modes",
        &[LESSON, LESSON],
    )
    .actions(&[
        ME.casts(BUMI),
        Resolve,
        mode(ME, 0),
        mode(ME, 2),
        ME.targets(names::FOREST),
        stack(1),
        Resolve,
        ME.counters(BUMI, CounterKind::PlusOne, 3),
        ME.counters(names::FOREST, CounterKind::PlusOne, 3),
    ]),
    bumi_enters(
        "Bumi's controller chooses one mode of the two they may",
        &[LESSON, LESSON],
    )
    .actions(&[
        ME.casts(BUMI),
        Resolve,
        mode(ME, 0),
        no_more(ME),
        stack(1),
        Resolve,
        ME.counters(BUMI, CounterKind::PlusOne, 3),
        ME.counters(names::FOREST, CounterKind::PlusOne, 0),
    ]),
    bumi_enters(
        "With no Lesson in the graveyard Bumi's ability is removed from the stack",
        &[CREATURE],
    )
    .actions(&[
        ME.casts(BUMI),
        Resolve,
        stack(0),
        ME.counters(BUMI, CounterKind::PlusOne, 0),
    ]),
];

/// Zuko, Conflicted's "choose one that hasn't been chosen and you lose 2 life —": a mode chosen
/// before is not offered again, and Zuko returned by its last mode is a new object with every
/// mode to choose, whose ability its new controller chooses for (see CR 400.7).
pub const UNCHOSEN: &[Scenario] = &[
    Scenario::new("Zuko's controller can't choose the same mode on their next turn")
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(P0, &[ZUKO])
        .library(P0, &[names::ISLAND, names::ISLAND, names::ISLAND])
        .library(P1, &[names::ISLAND, names::ISLAND])
        .actions(&[
            ME.passes(),
            THEM.passes(),
            advance_to(1, TurnStep::PrecombatMain),
            ME.deciding(DecisionKind::Mode, 4),
            mode(ME, 1),
            Resolve,
            ME.counters(ZUKO, CounterKind::PlusOne, 1),
            ME.life(18),
            advance_to(3, TurnStep::PrecombatMain),
            ME.deciding(DecisionKind::Mode, 3),
            mode(ME, 2),
            Resolve,
            ME.life(16),
        ]),
    Scenario::new("Zuko returns under the opponent's control with every mode to choose")
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(P0, &[ZUKO])
        .library(P0, &[names::ISLAND, names::ISLAND])
        .library(P1, &[names::ISLAND, names::ISLAND])
        .actions(&[
            ME.passes(),
            THEM.passes(),
            advance_to(1, TurnStep::PrecombatMain),
            mode(ME, 3),
            Resolve,
            THEM.controls(ZUKO, 1),
            ME.life(18),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.deciding(DecisionKind::Mode, 4),
            mode(THEM, 0),
            Resolve,
            THEM.life(18),
            THEM.has_cards(Zone::Hand, 2),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as that
/// card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(MOMO, CHOOSE_ONE), (BUMI, UP_TO), (ZUKO, UNCHOSEN)];
