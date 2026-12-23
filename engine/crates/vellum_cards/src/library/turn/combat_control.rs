//! Control of a player during their next combat phase
//! ([CR 724.2](https://yawgatog.com/resources/magic-rules/#R7242)).

use vellum_card::{Castings, FaceIx};
use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{Action, P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::{names, props};

pub(super) const SECRET: &str = names::SECRET_OF_BLOODBENDING;
const FLIER: &str = props::FLIER.card;
const SORCERY: &str = props::SORCERY.card;
const THOPTER: &str = props::COLORLESS_CREATURE.card;

/// The control lasts for the combat phase alone: the opponent decides for themself in the main
/// phase before it and in the one after it. With waterbend {10} paid it is the whole turn.
pub const COMBAT_CONTROL: &[Scenario] = &[
    Scenario::new("the control begins and ends with the combat phase")
        .battlefield(
            P0,
            &[names::ISLAND, names::ISLAND, names::ISLAND, names::ISLAND],
        )
        .hand(P0, &[SECRET])
        .library(P0, &[names::ISLAND, names::ISLAND])
        .battlefield(P1, &[names::PLAINS, FLIER, THOPTER])
        .hand(P1, &[SORCERY])
        .library(P1, &[names::ISLAND, names::ISLAND])
        .actions(&[
            ME.casts(SECRET),
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            // Passing, playing the Island they drew, or casting Oust.
            THEM.deciding(DecisionKind::Priority, 3),
            advance_to(2, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(FLIER),
            ME.done_attacking(),
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(17),
            THEM.casts(SORCERY),
            THEM.targets(THOPTER),
            Resolve,
            THEM.life(23),
        ]),
    Scenario::new("with waterbend {10} the control lasts for the turn")
        .battlefield(
            P0,
            &[
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                THOPTER,
                THOPTER,
                THOPTER,
                THOPTER,
                THOPTER,
                THOPTER,
                THOPTER,
                THOPTER,
                THOPTER,
                THOPTER,
            ],
        )
        .hand(P0, &[SECRET])
        .library(P0, &[names::ISLAND, names::ISLAND])
        .battlefield(P1, &[names::PLAINS])
        .hand(P1, &[SORCERY])
        .library(P1, &[names::ISLAND, names::ISLAND])
        .actions(&[
            Action::Cast {
                player: P0,
                card: SECRET,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            ME.tapped(THOPTER, 10),
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            ME.deciding(DecisionKind::Priority, 3),
        ]),
];
