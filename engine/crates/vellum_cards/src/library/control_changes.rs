//! Abilities that trigger when a player gains control of a permanent from another
//! ([CR 603.10d](https://yawgatog.com/resources/magic-rules/#R60310d)).

use vellum_engine::TurnStep;
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::tokens::TREASURE_TOKEN;
use crate::{names, props};

const ZIDANE: &str = names::ZIDANE_TANTALUS_THIEF;
const UNIFORM: &str = names::STOLEN_UNIFORM;

/// "Whenever an opponent gains control of a permanent from you, you create a Treasure token."
/// The end of the effect that lent its controller a creature is such an event.
pub const OPPONENT_GAINS: &[Scenario] =
    &[
        Scenario::new("a creature going back to its owner at end of turn makes a Treasure")
            .hand(P0, &[ZIDANE])
            .battlefield(
                P0,
                &[
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::PLAINS,
                ],
            )
            .battlefield(P1, &[props::VANILLA.card])
            .library(P1, &[names::ISLAND, names::ISLAND])
            .actions(&[
                ME.casts(ZIDANE),
                Resolve,
                Resolve,
                ME.controls(props::VANILLA.card, 1),
                ME.controls(TREASURE_TOKEN, 0),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.controls(props::VANILLA.card, 1),
                ME.controls(TREASURE_TOKEN, 1),
                THEM.controls(TREASURE_TOKEN, 0),
            ]),
    ];

/// "When you lose control of that Equipment this turn, if it's attached to a creature you
/// control, unattach it." The effect that gave control ends in the cleanup step, and the
/// delayed ability resolves in that same step
/// ([CR 514.3a](https://yawgatog.com/resources/magic-rules/#R5143a)): the creature is 2/1 again
/// on the next turn.
pub const YOU_LOSE_CONTROL: &[Scenario] =
    &[
        Scenario::new("the Equipment comes off when its controller loses it at end of turn")
            .hand(P0, &[UNIFORM])
            .battlefield(P0, &[props::VANILLA.card, names::ISLAND])
            .battlefield(P1, &[props::EQUIPMENT.card])
            .library(P1, &[names::ISLAND, names::ISLAND])
            .actions(&[
                ME.casts(UNIFORM),
                Resolve,
                ME.controls(props::EQUIPMENT.card, 1),
                ME.pt(props::VANILLA.card, 3, 2),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.controls(props::EQUIPMENT.card, 1),
                ME.pt(props::VANILLA.card, 2, 1),
            ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(ZIDANE, OPPONENT_GAINS), (UNIFORM, YOU_LOSE_CONTROL)];
