//! Abilities that trigger on blocks: "becomes blocked" once for each attacker, and "becomes
//! blocked by a creature" once for each creature that blocks it ([CR 509.3c], [CR 509.3d]).
//!
//! [CR 509.3c]: https://yawgatog.com/resources/magic-rules/#R5093c
//! [CR 509.3d]: https://yawgatog.com/resources/magic-rules/#R5093d

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const GROUND: &str = props::VANILLA.card;
/// A 1/2 with flying.
const CROW: &str = names::STORM_CROW;
const FLIER: &str = props::FLIER.card;
const STINGER: &str = names::SKYSTINGER;
const BEARS: &str = props::GREEN_CREATURE.card;

/// Gloom Sower attacks and both of the defending player's creatures block it: its ability
/// triggers once for each of them, so that player loses 4 life and Gloom Sower's controller
/// gains 4.
pub const BLOCKED_BY_EACH: &[Scenario] =
    &[
        Scenario::new("Gloom Sower blocked by two creatures triggers once for each blocker")
            .battlefield(P0, &[names::GLOOM_SOWER])
            .battlefield(P1, &[GROUND, BEARS])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(names::GLOOM_SOWER),
                Action::choose(P1, DecisionKind::Blocker, GROUND),
                Action::choose(P1, DecisionKind::Blocker, BEARS),
                ME.chooses(DecisionKind::TriggerOrder, names::GLOOM_SOWER),
                stack(2),
                Resolve,
                Resolve,
                THEM.life(16),
                ME.life(24),
                ME.passes(),
                ME.chooses(DecisionKind::DamageDivision, GROUND),
                ME.chooses(DecisionKind::DamageDivision, BEARS),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.has(Zone::Graveyard, GROUND, 1),
                THEM.has(Zone::Graveyard, BEARS, 1),
            ]),
    ];

/// Deeproot Warrior blocked by two creatures becomes blocked once, so it gets +1/+1 once.
pub const BLOCKED_ONCE: &[Scenario] =
    &[
        Scenario::new("Deeproot Warrior blocked by two creatures gets +1/+1 once")
            .battlefield(P0, &[names::DEEPROOT_WARRIOR])
            .battlefield(P1, &[GROUND, BEARS])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(names::DEEPROOT_WARRIOR),
                Action::choose(P1, DecisionKind::Blocker, GROUND),
                Action::choose(P1, DecisionKind::Blocker, BEARS),
                advance_to(1, TurnStep::DeclareBlockers),
                stack(1),
                Resolve,
                ME.pt(names::DEEPROOT_WARRIOR, 3, 3),
                ME.passes(),
                ME.chooses(DecisionKind::DamageDivision, GROUND),
                ME.chooses(DecisionKind::DamageDivision, BEARS),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.has(Zone::Graveyard, GROUND, 1),
                THEM.has(Zone::Graveyard, BEARS, 1),
                ME.has(Zone::Graveyard, names::DEEPROOT_WARRIOR, 1),
            ]),
    ];

/// "Whenever this creature blocks a creature with flying" ([CR 509.3b]): the attacker is read as
/// the block is declared, and a block of any other creature triggers nothing.
///
/// [CR 509.3b]: https://yawgatog.com/resources/magic-rules/#R5093b
pub const BLOCKS_A: &[Scenario] = &[
    Scenario::new("a blocker that names flying triggers when it blocks a creature with flying")
        .at(1, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[STINGER])
        .battlefield(P1, &[FLIER])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(FLIER),
            Action::choose(P0, DecisionKind::Blocker, STINGER),
            advance_to(1, TurnStep::DeclareBlockers),
            stack(1),
            Resolve,
            ME.pt(STINGER, 8, 3),
        ]),
    Scenario::new("a blocker that names flying ignores an attacker without it")
        .at(1, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[STINGER])
        .battlefield(P1, &[GROUND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(GROUND),
            Action::choose(P0, DecisionKind::Blocker, STINGER),
            advance_to(1, TurnStep::EndOfCombat),
            stack(0),
            ME.pt(STINGER, 3, 3),
        ]),
    Scenario::new("another creature's block of a creature with flying is not its own")
        .interaction(&[CROW])
        .at(1, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[STINGER, FLIER])
        .battlefield(P1, &[CROW])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(CROW),
            Action::choose(P0, DecisionKind::Blocker, FLIER),
            ME.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(1, TurnStep::EndOfCombat),
            stack(0),
            ME.pt(STINGER, 3, 3),
        ]),
    // The attacker's controller takes the next turn, so the bonus could outlast this one
    // without reaching the blocker's own turn.
    Scenario::new("the bonus for a block ends with the turn")
        .interaction(&[names::TIME_WARP, CROW])
        .at(1, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[STINGER])
        .permanents(
            P1,
            &[
                Permanent::new(CROW),
                Permanent::new(names::ISLAND),
                Permanent::new(names::ISLAND),
                Permanent::new(names::ISLAND),
                Permanent::new(names::ISLAND),
                Permanent::new(names::ISLAND),
            ],
        )
        .hand(P1, &[names::TIME_WARP])
        .library(P1, &[names::ISLAND, names::ISLAND])
        .actions(&[
            THEM.casts(names::TIME_WARP),
            THEM.targets_player(THEM),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(CROW),
            Action::choose(P0, DecisionKind::Blocker, STINGER),
            advance_to(1, TurnStep::DeclareBlockers),
            Resolve,
            ME.pt(STINGER, 8, 3),
            advance_to(2, TurnStep::PrecombatMain),
            ME.pt(STINGER, 3, 3),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (names::GLOOM_SOWER, BLOCKED_BY_EACH),
    (names::DEEPROOT_WARRIOR, BLOCKED_ONCE),
    (STINGER, BLOCKS_A),
];
