//! The dilemmas a player faced in a turn ([CR 700.17]): "An effect that refers to the number of
//! dilemmas a player has faced in a turn counts the number of spells and/or abilities the player
//! has chosen one or more modes for that turn."
//!
//! [CR 700.17]: https://yawgatog.com/resources/magic-rules/#R70017

use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{P0, Pick, Scenario};
use vellum_scenario_types::{Action, ME, Resolve, THEM, advance_to, stack};

use crate::names;

const SISKO: &str = names::CAPTAIN_BENJAMIN_SISKO;
const SLAGSTORM: &str = names::SLAGSTORM;
const CONFLUENCE: &str = names::FIERY_CONFLUENCE;
const FORK: &str = names::FORK;
const MOUNTAIN: &str = names::MOUNTAIN;
const OFFICER: &str = "Officer Token";

/// Player 0 chooses the second mode printed on the spell, which damages players.
const BURNS: Action = ME.answers(DecisionKind::Mode, Pick::Number { n: 1 });

/// A spell whose controller chose one mode and a spell whose controller chose three are two
/// dilemmas. The copy of the first is none, because a copy keeps the modes that were chosen for
/// the spell ([CR 707.10]).
///
/// [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
pub const DILEMMAS: &[Scenario] = &[Scenario::new(
    "Captain Benjamin Sisko makes one Officer for each modal spell cast and none for a copy",
)
.interaction(&[SLAGSTORM, CONFLUENCE, FORK])
.battlefield(
    P0,
    &[
        SISKO, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
        MOUNTAIN,
    ],
)
.hand(P0, &[SLAGSTORM, FORK, CONFLUENCE])
.actions(&[
    ME.casts(SLAGSTORM),
    BURNS,
    ME.casts(FORK),
    Resolve,
    stack(2),
    Resolve,
    THEM.life(17),
    Resolve,
    THEM.life(14),
    ME.casts(CONFLUENCE),
    BURNS,
    BURNS,
    BURNS,
    Resolve,
    THEM.life(8),
    ME.passes(),
    ME.done_attacking(),
    advance_to(1, TurnStep::End),
    Resolve,
    ME.controls(OFFICER, 2),
])];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(SISKO, DILEMMAS)];
