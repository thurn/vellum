//! A mode of a spell that changes the rules for a turn ([CR 700.2]): "Each of those options is a
//! mode." Only the mode that was chosen starts its rule change.
//!
//! [CR 700.2]: https://yawgatog.com/resources/magic-rules/#R7002

use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{Action, P0, P1, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::{names, props};

const SCHEME: &str = names::JAILBREAK_SCHEME;
const CREATURE: &str = props::VANILLA.card;
const BLOCKER: &str = props::GREEN_CREATURE.card;
const ISLAND: &str = names::ISLAND;

/// Player 0 chooses the mode printed at `index`, counted from 0.
const fn mode(index: u64) -> Action {
    ME.answers(DecisionKind::Mode, Pick::Number { n: index })
}

/// "Put a +1/+1 counter on target creature. It can't be blocked this turn."
const UNBLOCKABLE: &[Scenario] = &[
    Scenario::new("The mode that was chosen keeps its target from being blocked")
        .battlefield(P0, &[CREATURE, ISLAND, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[BLOCKER])
        .hand(P0, &[SCHEME])
        .actions(&[
            ME.casts(SCHEME),
            mode(0),
            ME.targets(CREATURE),
            Resolve,
            ME.counters(CREATURE, CounterKind::PlusOne, 1),
            ME.passes(),
            ME.attacks_with(CREATURE),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(17),
        ]),
    Scenario::new("The rule change ends with the turn")
        .battlefield(P0, &[CREATURE, ISLAND, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[BLOCKER])
        .hand(P0, &[SCHEME])
        .library(P0, &[ISLAND; 5])
        .library(P1, &[ISLAND; 5])
        .actions(&[
            ME.casts(SCHEME),
            mode(0),
            ME.targets(CREATURE),
            Resolve,
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.passes(),
            THEM.done_attacking(),
            advance_to(3, TurnStep::PrecombatMain),
            ME.passes(),
            ME.attacks_with(CREATURE),
            THEM.chooses(DecisionKind::Blocker, BLOCKER),
        ]),
    // The Island in hand keeps the main phase open once the stack is empty.
    Scenario::new("With both modes each has its own target")
        .battlefield(
            P0,
            &[CREATURE, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND],
        )
        .battlefield(P1, &[BLOCKER])
        .library(P1, &[ISLAND, ISLAND, ISLAND])
        .hand(P0, &[SCHEME, ISLAND])
        .actions(&[
            ME.casts(SCHEME),
            mode(0),
            mode(1),
            ME.targets(CREATURE),
            ME.targets(BLOCKER),
            Resolve,
            THEM.yes(),
            ME.counters(CREATURE, CounterKind::PlusOne, 1),
            THEM.controls(BLOCKER, 0),
            THEM.library_top(&[BLOCKER, ISLAND]),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(SCHEME, UNBLOCKABLE)];
