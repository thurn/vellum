//! A combat restriction and a combat requirement that an Aura makes of the creature it enchants:
//! "Enchanted creature can't attack alone." ([CR 508.1c]) and "Enchanted creature blocks each
//! combat if able." ([CR 509.1c]). The rule is about that creature whoever controls it, and
//! the permanent with bestow says the same of itself while it is a creature ([CR 702.103]).
//!
//! [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
//! [CR 509.1c]: https://yawgatog.com/resources/magic-rules/#R5091c
//! [CR 702.103]: https://yawgatog.com/resources/magic-rules/#R702103

use vellum_engine::card::{Castings, FaceIx};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::{names, props};

const BRAWLER: &str = names::SIGHTLESS_BRAWLER;
const SPIRESPINE: &str = names::SPIRESPINE;
const PLAINS: &str = names::PLAINS;
const FOREST: &str = names::FOREST;
const SWAMP: &str = names::SWAMP;
const MURDER: &str = names::MURDER;
const BEARS: &str = props::GREEN_CREATURE.card;
const GROUND: &str = props::VANILLA.card;
const FLIER: &str = props::FLIER.card;

/// Player 0 casts `card` for its bestow cost.
const fn bestowed(card: &'static str) -> Action {
    Action::Cast {
        player: P0,
        card,
        face: FaceIx::BESTOWED,
        costs: Castings::only(0),
    }
}

/// "This creature can't attack alone. Enchanted creature gets +3/+2 and can't attack alone."
const NOT_ALONE: &[Scenario] = &[
    Scenario::new("the only creature its controller has can't attack with Sightless Brawler on it")
        .hand(P0, &[BRAWLER])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, BEARS])
        .actions(&[
            // The one creature is the target.
            bestowed(BRAWLER),
            Resolve,
            ME.pt(BEARS, 5, 4),
            advance_to(1, TurnStep::PostcombatMain),
            ME.tapped(BEARS, 0),
            THEM.life(20),
        ]),
    Scenario::new("a creature with Sightless Brawler on it attacks together with another")
        .hand(P0, &[BRAWLER])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, BEARS, GROUND])
        .actions(&[
            bestowed(BRAWLER),
            ME.targets(BEARS),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            // The other creature had to attack too.
            ME.tapped(GROUND, 1),
            ME.tapped(BEARS, 1),
        ]),
    Scenario::new("an opponent's only creature can't attack with Sightless Brawler on it")
        .hand(P0, &[BRAWLER])
        .battlefield(P0, &[PLAINS; 5])
        .battlefield(P1, &[BEARS])
        .library(P1, &[FOREST])
        .actions(&[
            // The one creature is the target.
            bestowed(BRAWLER),
            Resolve,
            THEM.pt(BEARS, 5, 4),
            advance_to(2, TurnStep::PostcombatMain),
            THEM.tapped(BEARS, 0),
            ME.life(20),
        ]),
];

/// "This creature blocks each combat if able. Enchanted creature gets +4/+1 and blocks each combat
/// if able." It is one block, of any attacker.
const BLOCKS: &[Scenario] = &[
    Scenario::new("an opponent's creature with Spirespine on it must block one of two attackers")
        .hand(P0, &[SPIRESPINE])
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST, GROUND, FLIER])
        .battlefield(P1, &[BEARS, FLIER])
        .actions(&[
            bestowed(SPIRESPINE),
            ME.targets(BEARS),
            Resolve,
            THEM.pt(BEARS, 6, 3),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GROUND),
            ME.done_attacking(),
            // The two creatures: no declaration without the enchanted one is offered.
            THEM.deciding(DecisionKind::Blocker, 2),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            THEM.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(1, TurnStep::PostcombatMain),
            ME.has(Zone::Graveyard, GROUND, 1),
            THEM.life(20),
        ]),
    Scenario::new("a creature with Spirespine on it that can block nothing is not made to")
        .hand(P0, &[SPIRESPINE])
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST, FOREST, FLIER])
        .battlefield(P1, &[BEARS])
        .actions(&[
            bestowed(SPIRESPINE),
            ME.targets(BEARS),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(FLIER),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.has(Zone::Battlefield, BEARS, 1),
            ME.has(Zone::Battlefield, FLIER, 1),
        ]),
    Scenario::new("Spirespine must block itself once the creature it enchanted is gone")
        .interaction(&[MURDER])
        .hand(P0, &[SPIRESPINE, MURDER])
        .battlefield(
            P0,
            &[
                FOREST, FOREST, FOREST, FOREST, FOREST, SWAMP, SWAMP, SWAMP, FLIER,
            ],
        )
        .battlefield(P1, &[BEARS, GROUND])
        .library(P1, &[FOREST])
        .actions(&[
            bestowed(SPIRESPINE),
            ME.targets(BEARS),
            Resolve,
            ME.casts(MURDER),
            ME.targets(BEARS),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            ME.pt(SPIRESPINE, 4, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(GROUND),
            ME.deciding(DecisionKind::Blocker, 2),
            ME.chooses(DecisionKind::Blocker, SPIRESPINE),
            ME.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(2, TurnStep::PostcombatMain),
            THEM.has(Zone::Graveyard, GROUND, 1),
            ME.life(20),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(BRAWLER, NOT_ALONE), (SPIRESPINE, BLOCKS)];
