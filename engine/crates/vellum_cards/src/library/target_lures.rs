//! "All creatures able to block target creature this turn do so": a requirement that a resolving
//! ability starts ([`vellum_card::Governed::MustBlock`]) ([CR 509.1c]).
//!
//! [CR 509.1c]: https://yawgatog.com/resources/magic-rules/#R5091c

use vellum_card::Castings;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const ARBORMAGE: &str = names::TAUNTING_ARBORMAGE;
const FOREST: &str = names::FOREST;
const SWAMP: &str = names::SWAMP;
const GROUND: &str = props::VANILLA.card;
const BEARS: &str = props::GREEN_CREATURE.card;
const FLASH: &str = props::FLASH_CREATURE.card;

const LURE: &str = names::LURE;
const DOMINANCE_CARD: &str = names::DECLARE_DOMINANCE;
const WOLF: &str = props::GREEN_WHITE_CREATURE.card;
const ARTIFACT_CREATURE: &str = props::COLORLESS_CREATURE.card;
/// A 1/1 with haste, which can attack on the turn it comes back.
const HASTY: &str = names::RAGING_GOBLIN;
const CLOUDSHIFT: &str = names::CLOUDSHIFT;
const UNSUMMON: &str = names::UNSUMMON;
const ISLAND: &str = names::ISLAND;
const PLAINS: &str = names::PLAINS;

const KICKED: Action = Action::Cast {
    player: P0,
    card: ARBORMAGE,
    face: vellum_card::FaceIx::FRONT,
    costs: Castings::only(0),
};

/// The effect names the attacker, not the creatures that must block it, so a creature that enters
/// after it began must block too. It ends with the turn.
const KICKED_LURE: &[Scenario] = &[
    Scenario::new("a creature that enters after Taunting Arbormage's ability resolved must block")
        .battlefield(
            P0,
            &[GROUND, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST],
        )
        .battlefield(P1, &[BEARS, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[ARBORMAGE])
        .hand(P1, &[FLASH])
        .actions(&[
            KICKED,
            Resolve,
            ME.targets(GROUND),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            THEM.casts(FLASH),
            ME.attacks_with(GROUND),
            // Done is withheld while either creature could still block.
            THEM.deciding(DecisionKind::Blocker, 2),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            ME.chooses(DecisionKind::DamageDivision, BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            ME.has(Zone::Graveyard, GROUND, 1),
            THEM.life(20),
        ]),
    Scenario::new("on a later turn nothing must block the creature Taunting Arbormage chose")
        .battlefield(
            P0,
            &[GROUND, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST],
        )
        .battlefield(P1, &[BEARS])
        .library(P0, &[FOREST, FOREST])
        .library(P1, &[FOREST, FOREST])
        .hand(P0, &[ARBORMAGE])
        .actions(&[
            KICKED,
            Resolve,
            ME.targets(GROUND),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.done_attacking(),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GROUND),
            ME.done_attacking(),
            // Done and the creature.
            THEM.deciding(DecisionKind::Blocker, 2),
            THEM.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(3, TurnStep::PostcombatMain),
            THEM.life(18),
        ]),
    Scenario::new("Taunting Arbormage cast without its kicker triggers nothing")
        .battlefield(P0, &[GROUND, FOREST, FOREST, FOREST])
        .hand(P0, &[ARBORMAGE])
        .actions(&[ME.casts(ARBORMAGE), Resolve, stack(0)]),
];

/// Each lure is a requirement of its own ([CR 509.1c]), so one creature that could block either of
/// two obeys as many whichever it blocks. The effect is about the permanent it chose, which does
/// not come back as the same object (see [CR 400.7]).
///
/// [CR 509.1c]: https://yawgatog.com/resources/magic-rules/#R5091c
/// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
const DOMINANCE: &[Scenario] = &[
    Scenario::new("two Declare Dominance effects on one attacker outweigh one on another")
        .hand(P0, &[DOMINANCE_CARD, DOMINANCE_CARD, DOMINANCE_CARD])
        .battlefield(
            P0,
            &[
                GROUND, BEARS, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST,
                FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST,
            ],
        )
        .battlefield(P1, &[FLASH])
        .actions(&[
            ME.casts(DOMINANCE_CARD),
            ME.targets(GROUND),
            Resolve,
            ME.casts(DOMINANCE_CARD),
            ME.targets(GROUND),
            Resolve,
            ME.casts(DOMINANCE_CARD),
            ME.targets(BEARS),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GROUND),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(15),
        ]),
    Scenario::new(
        "each untapped creature must block Declare Dominance's target, and a tapped one not",
    )
    .battlefield(P0, &[GROUND, FOREST, FOREST, FOREST, FOREST, FOREST])
    .battlefield(P1, &[BEARS, WOLF])
    .permanents(P1, &[Permanent::new(ARTIFACT_CREATURE).tapped()])
    .hand(P0, &[DOMINANCE_CARD])
    .actions(&[
        ME.casts(DOMINANCE_CARD),
        ME.targets(GROUND),
        Resolve,
        ME.pt(GROUND, 5, 4),
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(GROUND),
        // Done is withheld until both block.
        THEM.deciding(DecisionKind::Blocker, 2),
        THEM.chooses(DecisionKind::Blocker, BEARS),
        ME.chooses(DecisionKind::DamageDivision, BEARS),
        ME.chooses(DecisionKind::DamageDivision, WOLF),
        advance_to(1, TurnStep::PostcombatMain),
        THEM.has(Zone::Graveyard, WOLF, 1),
        THEM.life(20),
    ]),
    Scenario::new("one creature blocks either of the two that Declare Dominance chose")
        .battlefield(
            P0,
            &[
                GROUND, BEARS, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST,
                FOREST, FOREST,
            ],
        )
        .battlefield(P1, &[WOLF])
        .hand(P0, &[DOMINANCE_CARD, DOMINANCE_CARD])
        .actions(&[
            ME.casts(DOMINANCE_CARD),
            ME.targets(GROUND),
            Resolve,
            ME.casts(DOMINANCE_CARD),
            ME.targets(BEARS),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GROUND),
            ME.attacks_with(BEARS),
            THEM.chooses(DecisionKind::BlockTarget, BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(15),
        ]),
    Scenario::new("Declare Dominance does nothing once its target has left")
        .battlefield(P0, &[GROUND, BEARS, FOREST, FOREST, FOREST, FOREST, FOREST])
        .battlefield(P1, &[WOLF, ISLAND])
        .hand(P0, &[DOMINANCE_CARD])
        .hand(P1, &[UNSUMMON])
        .interaction(&[UNSUMMON])
        .actions(&[
            ME.casts(DOMINANCE_CARD),
            ME.targets(GROUND),
            THEM.casts(UNSUMMON),
            THEM.targets(GROUND),
            Resolve,
            stack(0),
            ME.has(Zone::Hand, GROUND, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            THEM.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
        ]),
    Scenario::new("a creature that left and came back is not the one Declare Dominance chose")
        .battlefield(P0, &[HASTY, FOREST, FOREST, FOREST, FOREST, FOREST, PLAINS])
        .battlefield(P1, &[WOLF])
        .hand(P0, &[DOMINANCE_CARD, CLOUDSHIFT])
        .interaction(&[CLOUDSHIFT, HASTY])
        .actions(&[
            ME.casts(DOMINANCE_CARD),
            ME.targets(HASTY),
            Resolve,
            ME.pt(HASTY, 4, 4),
            ME.casts(CLOUDSHIFT),
            Resolve,
            ME.pt(HASTY, 1, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(HASTY),
            THEM.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(19),
        ]),
];

const REPEATED_LURE: &[Scenario] =
    &[
        Scenario::new("two Lures on one attacker outweigh one on another")
            .hand(P0, &[LURE, LURE, LURE])
            .battlefield(
                P0,
                &[
                    GROUND, BEARS, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST,
                    FOREST,
                ],
            )
            .battlefield(P1, &[FLASH])
            .actions(&[
                ME.casts(LURE),
                ME.targets(GROUND),
                Resolve,
                ME.casts(LURE),
                ME.targets(GROUND),
                Resolve,
                ME.casts(LURE),
                ME.targets(BEARS),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(GROUND),
                ME.attacks_with(BEARS),
                advance_to(1, TurnStep::EndOfCombat),
                ME.has(Zone::Graveyard, GROUND, 1),
                THEM.life(18),
            ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (ARBORMAGE, KICKED_LURE),
    (DOMINANCE_CARD, DOMINANCE),
    (LURE, REPEATED_LURE),
];
