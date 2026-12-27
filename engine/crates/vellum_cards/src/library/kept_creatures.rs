//! "Chooses up to two creatures they control, then sacrifices the rest", at a player's own end
//! step (see [CR 701.21a](https://yawgatog.com/resources/magic-rules/#R70121a)).

use vellum_engine::TurnStep;
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, THEM, advance_to};

use crate::{names, props};

const DEMON: &str = names::ARCHFIEND_OF_DEPRAVITY;

/// The Demon asks nothing at its own controller's end step.
const OWN_END_STEP: &[Scenario] = &[Scenario::new("The Demon's controller keeps every creature")
    .at(1, P0, TurnStep::PostcombatMain)
    .battlefield(
        P0,
        &[
            DEMON,
            props::VANILLA.card,
            props::FLIER.card,
            props::GREEN_CREATURE.card,
        ],
    )
    .library(P0, &[names::ISLAND])
    .library(P1, &[names::ISLAND])
    .actions(&[
        advance_to(2, TurnStep::Upkeep),
        ME.controls(props::VANILLA.card, 1),
        ME.controls(props::FLIER.card, 1),
        ME.controls(props::GREEN_CREATURE.card, 1),
        THEM.life(20),
    ])];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(DEMON, OWN_END_STEP)];
