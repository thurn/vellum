//! Abilities that trigger when a player gains control of a permanent from another
//! ([CR 603.10d](https://yawgatog.com/resources/magic-rules/#R60310d)), and instructions to
//! sacrifice a permanent that another player controls by then.

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Pick, Resolve, THEM, advance_to, stack};

use crate::tokens::TREASURE_TOKEN;
use crate::{names, props};

const ZIDANE: &str = names::ZIDANE_TANTALUS_THIEF;
const UNIFORM: &str = names::STOLEN_UNIFORM;
const GORBAG: &str = names::GORBAG_OF_MINAS_MORGUL;
const SHRIKE: &str = names::IMPALER_SHRIKE;
const RANSOM: &str = names::SOUL_RANSOM;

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

/// Five Mountains for Turn Against: "Gain control of target creature until end of turn."
const TURN_AGAINST_LANDS: &[&str] = &[names::MOUNTAIN; 5];

/// A creature that P0 controls deals combat damage to P1, who may respond with Turn Against.
const fn hits(name: &'static str, permanents: &'static [&'static str]) -> Scenario {
    Scenario::new(name)
        .interaction(&[names::TURN_AGAINST])
        .battlefield(P0, permanents)
        .library(P0, &[names::ISLAND; 4])
        .battlefield(P1, TURN_AGAINST_LANDS)
        .hand(P1, &[names::TURN_AGAINST])
}

/// "Whenever a Goblin or Orc you control deals combat damage to a player, you may sacrifice it."
/// Once another player controls the creature there is nothing to choose
/// ([CR 701.21a](https://yawgatog.com/resources/magic-rules/#R70121a)): "A player can't sacrifice
/// something that isn't a permanent, or something that's a permanent they don't control."
pub const YOU_MAY_SACRIFICE_IT: &[Scenario] = &[
    hits(
        "the Orc that dealt the damage is sacrificed for a card",
        &[GORBAG],
    )
    .actions(&[
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        THEM.passes(),
        ME.attacks_with(GORBAG),
        advance_to(1, TurnStep::CombatDamage),
        Resolve,
        ME.yes(),
        ME.has(Zone::Graveyard, GORBAG, 1),
        // "When you do, choose one —": draw a card.
        ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
        Resolve,
        ME.has_cards(Zone::Hand, 1),
    ]),
    hits(
        "an Orc that an opponent took in response is not sacrificed",
        &[GORBAG],
    )
    .actions(&[
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        THEM.passes(),
        ME.attacks_with(GORBAG),
        advance_to(1, TurnStep::CombatDamage),
        ME.passes(),
        THEM.casts(names::TURN_AGAINST),
        // Nobody can respond after Turn Against, so the trigger resolves too. It asks nothing, and
        // no mode is chosen for a sacrifice that didn't happen.
        Resolve,
        stack(0),
        THEM.controls(GORBAG, 1),
        ME.has(Zone::Graveyard, GORBAG, 0),
        ME.has_cards(Zone::Hand, 0),
    ]),
];

/// "Whenever this creature deals combat damage to a player, you may sacrifice it." The ability's
/// own source is no more its first controller's to sacrifice than any other permanent is.
pub const YOU_MAY_SACRIFICE_THIS: &[Scenario] = &[hits(
    "a creature that an opponent took in response can't be sacrificed by its trigger",
    &[SHRIKE],
)
.actions(&[
    advance_to(1, TurnStep::BeginningOfCombat),
    ME.passes(),
    THEM.passes(),
    ME.attacks_with(SHRIKE),
    advance_to(1, TurnStep::CombatDamage),
    ME.passes(),
    THEM.casts(names::TURN_AGAINST),
    Resolve,
    stack(0),
    THEM.controls(SHRIKE, 1),
    ME.has(Zone::Graveyard, SHRIKE, 0),
    ME.has_cards(Zone::Hand, 0),
])];

/// "This Aura's controller sacrifices it, then draws two cards. Only your opponents may activate
/// this ability.": the Aura's controller does, not the opponent who activates it.
pub const THIS_AURAS_CONTROLLER_SACRIFICES_IT: &[Scenario] =
    &[
        Scenario::new("an opponent's activation makes the Aura's controller sacrifice it and draw")
            .battlefield(
                P0,
                &[names::ISLAND, names::ISLAND, names::SWAMP, names::SWAMP],
            )
            .hand(P0, &[RANSOM])
            .library(P0, &[names::ISLAND; 4])
            .battlefield(P1, &[props::VANILLA.card])
            .hand(P1, &[names::MOUNTAIN, names::MOUNTAIN])
            .actions(&[
                ME.casts(RANSOM),
                Resolve,
                ME.controls(props::VANILLA.card, 1),
                ME.passes(),
                THEM.activates(RANSOM, 2),
                ME.has(Zone::Graveyard, RANSOM, 1),
                ME.has_cards(Zone::Hand, 2),
                THEM.has_cards(Zone::Hand, 0),
                THEM.controls(props::VANILLA.card, 1),
            ]),
    ];

/// "When this Aura leaves the battlefield, that creature's controller sacrifices it": whoever
/// controls the creature by then does, also a player other than the ability's controller.
pub const ITS_CONTROLLER_SACRIFICES_IT: &[Scenario] =
    &[
        Scenario::new("a returned creature that an opponent took is sacrificed by them")
            .interaction(&[names::TURN_AGAINST, names::GET_LOST])
            .hand(P0, &[names::ANIMATE_DEAD, names::GET_LOST])
            .battlefield(
                P0,
                &[names::SWAMP, names::SWAMP, names::PLAINS, names::PLAINS],
            )
            .graveyard(P0, &[props::VANILLA.card])
            .battlefield(P1, TURN_AGAINST_LANDS)
            .hand(P1, &[names::TURN_AGAINST])
            .actions(&[
                ME.casts(names::ANIMATE_DEAD),
                Resolve,
                Resolve,
                ME.controls(props::VANILLA.card, 1),
                ME.passes(),
                THEM.casts(names::TURN_AGAINST),
                Resolve,
                THEM.controls(props::VANILLA.card, 1),
                ME.casts(names::GET_LOST),
                ME.targets(names::ANIMATE_DEAD),
                Resolve,
                Resolve,
                THEM.controls(props::VANILLA.card, 0),
                ME.has(Zone::Graveyard, props::VANILLA.card, 1),
            ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (ZIDANE, OPPONENT_GAINS),
    (UNIFORM, YOU_LOSE_CONTROL),
    (GORBAG, YOU_MAY_SACRIFICE_IT),
    (SHRIKE, YOU_MAY_SACRIFICE_THIS),
    (RANSOM, THIS_AURAS_CONTROLLER_SACRIFICES_IT),
    (names::ANIMATE_DEAD, ITS_CONTROLLER_SACRIFICES_IT),
];
