//! A creature that can't attack during extra turns ([CR 500.7], [CR 508.1c]), and an ability that
//! triggers when either its source or the creature its source enchants attacks ([CR 508.3a]), as a
//! permanent with bestow has it ([CR 702.103b]).
//!
//! [CR 500.7]: https://yawgatog.com/resources/magic-rules/#R5007
//! [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
//! [CR 508.3a]: https://yawgatog.com/resources/magic-rules/#R5083a
//! [CR 702.103b]: https://yawgatog.com/resources/magic-rules/#R702103b

use vellum_engine::card::{Castings, FaceIx};
use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{Action, P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::{names, props};

const MEDOMAI: &str = names::MEDOMAI_THE_AGELESS;
const EMISSARY: &str = names::HELIODS_EMISSARY;
const WALK: &str = names::TIME_WALK;
const THREATEN: &str = names::ACT_OF_TREASON;
const ISLAND: &str = names::ISLAND;
const PLAINS: &str = names::PLAINS;
const MOUNTAIN: &str = names::MOUNTAIN;
const BEARS: &str = props::GREEN_CREATURE.card;
const ELK: &str = props::VANILLA.card;

/// "Medomai can't attack during extra turns." Each question about attackers lists the creatures
/// that can attack and the end of the declaration.
pub const NOT_IN_EXTRA_TURNS: &[Scenario] = &[
    Scenario::new("Medomai attacks in a normal turn and not in the extra turn that it gives")
        .battlefield(P0, &[MEDOMAI, BEARS])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.deciding(DecisionKind::Attacker, 3),
            ME.attacks_with(MEDOMAI),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(16),
            advance_to(2, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.deciding(DecisionKind::Attacker, 2),
            ME.attacks_with(BEARS),
            advance_to(2, TurnStep::PostcombatMain),
            THEM.life(14),
            // The turn order goes on: player 1's turn 3, then a turn of player 0's that is not
            // extra, in which Medomai can attack again.
            advance_to(4, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.deciding(DecisionKind::Attacker, 3),
            ME.done_attacking(),
        ]),
    Scenario::new("Medomai can attack in neither of two extra turns that spells gave")
        .interaction(&[WALK])
        .battlefield(P0, &[MEDOMAI, BEARS, ISLAND, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[WALK, WALK])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.casts(WALK),
            Resolve,
            ME.casts(WALK),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.deciding(DecisionKind::Attacker, 2),
            ME.done_attacking(),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.deciding(DecisionKind::Attacker, 2),
            ME.done_attacking(),
        ]),
    // Its ruling: "In very rare cases, an opponent may be taking an extra turn and gain control of
    // Medomai. Medomai can't attack during that turn."
    Scenario::new("An opponent who takes Medomai in their extra turn can't attack with it")
        .interaction(&[WALK, THREATEN])
        .battlefield(P0, &[ISLAND, ISLAND, MOUNTAIN, MOUNTAIN, MOUNTAIN, BEARS])
        .hand(P0, &[WALK, THREATEN])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[MEDOMAI])
        .actions(&[
            ME.casts(WALK),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::PrecombatMain),
            ME.casts(THREATEN),
            ME.targets(MEDOMAI),
            Resolve,
            ME.controls(MEDOMAI, 1),
            advance_to(2, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.deciding(DecisionKind::Attacker, 2),
            ME.done_attacking(),
        ]),
];

/// Player 0 casts Heliod's Emissary for its bestow cost.
const BESTOWED: Action = Action::Cast {
    player: P0,
    card: EMISSARY,
    face: FaceIx::BESTOWED,
    costs: Castings::only(0),
};

/// "Whenever Heliod's Emissary or enchanted creature attacks, tap target creature an opponent
/// controls."
pub const THIS_OR_ENCHANTED: &[Scenario] = &[
    Scenario::new("Heliod's Emissary triggers on its own attack as a creature")
        .battlefield(P0, &[EMISSARY, BEARS])
        .battlefield(P1, &[ELK])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(EMISSARY),
            ME.done_attacking(),
            Resolve,
            THEM.tapped(ELK, 1),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(17),
        ]),
    Scenario::new("Heliod's Emissary doesn't trigger as another creature attacks")
        .battlefield(P0, &[EMISSARY, BEARS])
        .battlefield(P1, &[ELK])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.done_attacking(),
            // The untapped creature is asked to block, so nothing tapped it.
            THEM.deciding(DecisionKind::Blocker, 2),
            THEM.tapped(ELK, 0),
        ]),
    Scenario::new("Bestowed Heliod's Emissary triggers as the enchanted creature attacks")
        .battlefield(
            P0,
            &[
                PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, BEARS,
            ],
        )
        .hand(P0, &[EMISSARY])
        .battlefield(P1, &[ELK])
        .actions(&[
            BESTOWED,
            ME.targets(BEARS),
            Resolve,
            ME.pt(BEARS, 5, 5),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            Resolve,
            THEM.tapped(ELK, 1),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(15),
        ]),
    // The ability is its controller's, whoever controls the enchanted creature.
    Scenario::new("Heliod's Emissary on an opponent's creature triggers as that player attacks")
        .battlefield(P0, &[PLAINS; 7])
        .hand(P0, &[EMISSARY])
        .battlefield(P1, &[ELK, BEARS])
        .library(P1, &[ISLAND])
        .actions(&[
            BESTOWED,
            ME.targets(BEARS),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(BEARS),
            THEM.done_attacking(),
            ME.targets(ELK),
            Resolve,
            THEM.tapped(ELK, 1),
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(15),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(MEDOMAI, NOT_IN_EXTRA_TURNS), (EMISSARY, THIS_OR_ENCHANTED)];
