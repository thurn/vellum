//! Delayed triggered abilities
//! ([CR 603.7](https://yawgatog.com/resources/magic-rules/#R6037)).

use vellum_engine::card::{Castings, FaceIx, ManaColor};
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::tokens::LANDER_TOKEN;
use crate::{names, props};

const LANDSEEKER: &str = names::KAV_LANDSEEKER;
const TEFERI: &str = names::TEFERI_HERO_OF_DOMINARIA;

/// A delayed ability an effect made triggers once
/// ([CR 603.7b](https://yawgatog.com/resources/magic-rules/#R6037b)): "A delayed triggered
/// ability will trigger only once--the next time its trigger event occurs--unless it has a
/// stated duration". Its controller taps two Plains for two artifacts and untaps one of them
/// at the first end step. At the second nothing triggers: the other Plains is still tapped
/// and the stack is empty.
pub const SCENARIOS: &[Scenario] =
    &[
        Scenario::new("A delayed ability triggers at the next end step and at no later one")
            .permanents(
                P0,
                &[
                    Permanent::new(TEFERI),
                    Permanent::new(names::PLAINS),
                    Permanent::new(names::PLAINS),
                ],
            )
            .hand(P0, &[props::ARTIFACT.card, props::ARTIFACT.card])
            .library(P0, &[names::ISLAND, names::ISLAND, names::ISLAND])
            .permanents(P1, &[Permanent::new(names::ISLAND)])
            .library(P1, &[names::ISLAND, names::ISLAND])
            .actions(&[
                Action::cast(P0, props::ARTIFACT.card),
                Action::Resolve,
                Action::cast(P0, props::ARTIFACT.card),
                Action::Resolve,
                Action::activate(P0, TEFERI, 0),
                Action::Resolve,
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Stack { count: 1 }),
                Action::Resolve,
                Action::choose(P0, DecisionKind::ChooseUpTo, names::PLAINS),
                Action::answer(P0, DecisionKind::ChooseUpTo, Pick::Done),
                Action::AdvanceTo {
                    turn: 2,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Stack { count: 0 }),
                Action::assert(Assertion::Tapped {
                    player: P0,
                    card: names::PLAINS,
                    count: 1,
                }),
            ]),
    ];

const DRAIN: &str = names::MANA_DRAIN;
const WISP: &str = names::FLICKERWISP;
const SKYDIVER: &str = props::THIEF.card;
const MYR: &str = names::GOLD_MYR;

/// The delayed mana ability resolves at the caster's first subsequent main phase, then
/// leaves no ability on the stack at the caster's next turn.
pub const NEXT_MAIN_PHASE: &[Scenario] =
    &[
        Scenario::new("Mana Drain adds mana at only the next main phase")
            .battlefield(P0, &[names::ISLAND, names::ISLAND, names::PLAINS])
            .hand(P0, &[props::ARTIFACT.card, DRAIN])
            .library(P0, &[names::ISLAND; 2])
            .battlefield(P1, &[names::ISLAND; 2])
            .hand(P1, &[props::INSTANT.card])
            .actions(&[
                ME.casts(props::ARTIFACT.card),
                ME.passes(),
                THEM.casts(props::INSTANT.card),
                ME.casts(DRAIN),
                ME.targets(props::INSTANT.card),
                Resolve,
                Resolve,
                ME.mana(ManaColor::Colorless, 0),
                advance_to(1, TurnStep::PostcombatMain),
                stack(1),
                Resolve,
                ME.mana(ManaColor::Colorless, 2),
                advance_to(3, TurnStep::PrecombatMain),
                stack(0),
                ME.mana(ManaColor::Colorless, 0),
            ]),
    ];

/// The exiled object is no longer affected by the effect that stole it. It returns
/// untapped under its owner's control at the beginning of the end step.
pub const RETURN_TO_OWNER: &[Scenario] =
    &[
        Scenario::new("The delayed return gives a stolen creature back untapped")
            .interaction(&[MYR])
            .battlefield(
                P0,
                &[
                    names::ISLAND,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                ],
            )
            .permanents(P1, &[Permanent::new(MYR).tapped()])
            .hand(P0, &[SKYDIVER, WISP])
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: SKYDIVER,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                ME.x(2),
                Resolve,
                Resolve,
                ME.controls(MYR, 1),
                ME.tapped(MYR, 1),
                ME.casts(WISP),
                Resolve,
                ME.targets(MYR),
                Resolve,
                THEM.has(Zone::Exile, MYR, 1),
                ME.controls(MYR, 0),
                THEM.controls(MYR, 0),
                advance_to(1, TurnStep::End),
                stack(1),
                Resolve,
                THEM.controls(MYR, 1),
                THEM.tapped(MYR, 0),
                ME.controls(MYR, 0),
                THEM.has(Zone::Exile, MYR, 0),
            ]),
    ];

/// "At the beginning of the end step on your next turn, sacrifice that token." The ability
/// waits through this turn and the other player's, and does nothing to a token that has left
/// ([CR 603.7c]).
///
/// [CR 603.7c]: https://yawgatog.com/resources/magic-rules/#R6037c
const YOUR_NEXT_TURN: &[Scenario] = &[
    Scenario::new("a delayed sacrifice waits for the end step of its controller's next turn")
        .battlefield(P0, &[names::MOUNTAIN; 4])
        .hand(P0, &[LANDSEEKER])
        .library(P0, &[names::MOUNTAIN; 3])
        .library(P1, &[names::MOUNTAIN; 3])
        .actions(&[
            ME.casts(LANDSEEKER),
            Resolve,
            Resolve,
            ME.controls(LANDER_TOKEN, 1),
            advance_to(1, TurnStep::End),
            stack(0),
            advance_to(2, TurnStep::End),
            stack(0),
            ME.controls(LANDER_TOKEN, 1),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(3, TurnStep::End),
            stack(1),
            Resolve,
            ME.controls(LANDER_TOKEN, 0),
        ]),
    Scenario::new("an extra turn is its controller's next turn")
        .interaction(&[names::TIME_WARP])
        .battlefield(P0, &[names::MOUNTAIN; 4])
        .permanents(P0, &[Permanent::new(names::ISLAND); 5])
        .hand(P0, &[LANDSEEKER, names::TIME_WARP])
        .library(P0, &[names::MOUNTAIN; 3])
        .actions(&[
            ME.casts(LANDSEEKER),
            Resolve,
            Resolve,
            ME.casts(names::TIME_WARP),
            ME.targets_player(ME),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::End),
            stack(1),
            Resolve,
            ME.controls(LANDER_TOKEN, 0),
        ]),
    Scenario::new("a delayed sacrifice of a token that has left does nothing")
        .battlefield(P0, &[names::MOUNTAIN; 6])
        .hand(P0, &[LANDSEEKER])
        .library(P0, &[names::MOUNTAIN; 4])
        .library(P1, &[names::MOUNTAIN; 3])
        .actions(&[
            ME.casts(LANDSEEKER),
            Resolve,
            Resolve,
            ME.activates(LANDER_TOKEN, 0),
            Resolve,
            ME.picks_up_to(names::MOUNTAIN),
            ME.controls(LANDER_TOKEN, 0),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(3, TurnStep::End),
            stack(1),
            Resolve,
            ME.controls(LANDSEEKER, 1),
        ]),
];

const CLONE_SAGA: &str = names::THE_CLONE_SAGA;
const BEARS: &str = names::GRIZZLY_BEARS;
const WATCHWOLF: &str = names::WATCHWOLF;

/// "Choose a card name. Whenever a creature with the chosen name deals combat damage to a player
/// this turn, draw a card." The ability asks each creature its name as it deals the damage
/// ([CR 201.2a](https://yawgatog.com/resources/magic-rules/#R2012a)), and triggers each time
/// until the turn ends
/// ([CR 603.7b](https://yawgatog.com/resources/magic-rules/#R6037b)).
pub const CHOSEN_NAME: &[Scenario] = &[
    Scenario::new("Only creatures with the chosen name draw a card this turn")
        .at(1, P0, TurnStep::PostcombatMain)
        .permanents(
            P0,
            &[
                Permanent::new(CLONE_SAGA).counters(CounterKind::Lore, 2),
                Permanent::new(BEARS),
                Permanent::new(BEARS),
                Permanent::new(WATCHWOLF),
            ],
        )
        .library(P0, &[names::ISLAND; 6])
        .library(P1, &[names::ISLAND; 6])
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            ME.names(BEARS),
            ME.controls(CLONE_SAGA, 0),
            ME.has_cards(Zone::Hand, 1),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.attacks_with(BEARS),
            ME.attacks_with(WATCHWOLF),
            advance_to(3, TurnStep::CombatDamage),
            stack(2),
            Resolve,
            Resolve,
            ME.has_cards(Zone::Hand, 3),
        ]),
    Scenario::new("A creature with another name draws nothing")
        .at(1, P0, TurnStep::PostcombatMain)
        .permanents(
            P0,
            &[
                Permanent::new(CLONE_SAGA).counters(CounterKind::Lore, 2),
                Permanent::new(WATCHWOLF),
            ],
        )
        .library(P0, &[names::ISLAND; 6])
        .library(P1, &[names::ISLAND; 6])
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            ME.names(CLONE_SAGA),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(WATCHWOLF),
            advance_to(3, TurnStep::PostcombatMain),
            THEM.life(17),
            ME.has_cards(Zone::Hand, 1),
        ]),
    // See CR 612.8: "That object loses any names it had and has only the specified name."
    Scenario::new("A creature that an effect renamed has lost the chosen name")
        .interaction(&[names::WITNESS_PROTECTION])
        .at(1, P0, TurnStep::PostcombatMain)
        .permanents(
            P0,
            &[
                Permanent::new(CLONE_SAGA).counters(CounterKind::Lore, 2),
                Permanent::new(BEARS),
                Permanent::new(names::ISLAND),
            ],
        )
        .hand(P0, &[names::WITNESS_PROTECTION])
        .library(P0, &[names::ISLAND; 6])
        .library(P1, &[names::ISLAND; 6])
        .actions(&[
            ME.casts(names::WITNESS_PROTECTION),
            Resolve,
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            ME.names(BEARS),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            advance_to(3, TurnStep::PostcombatMain),
            THEM.life(19),
            ME.has_cards(Zone::Hand, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (names::TEFERI_HERO_OF_DOMINARIA, SCENARIOS),
    (names::MANA_DRAIN, NEXT_MAIN_PHASE),
    (names::FLICKERWISP, RETURN_TO_OWNER),
    (LANDSEEKER, YOUR_NEXT_TURN),
    (CLONE_SAGA, CHOSEN_NAME),
];
