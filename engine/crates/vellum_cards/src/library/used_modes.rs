//! An activated ability that says "choose one that hasn't been chosen"
//! ([`vellum_card::ModeCount::ONE_UNCHOSEN`]).

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::{names, props};

const BOWLS: &str = names::THREE_BOWLS_OF_PORRIDGE;
const KEY: &str = names::VOLTAIC_KEY;
const CREATURE: &str = props::GREEN_CREATURE.card;
const STIFLE: &str = names::STIFLE;
const WASTES: &str = names::WASTES;

/// Its controller chooses the mode printed at `index`, counted from 0.
const fn mode(index: u8) -> Action {
    ME.answers(DecisionKind::Mode, Pick::Number { n: index as u64 })
}

/// A mode or a target with nothing else to choose is chosen without a question.
const UNCHOSEN: &[Scenario] = &[
    Scenario::new("A bowl eaten is not offered again")
        .interaction(&[KEY])
        .battlefield(P0, &[BOWLS, KEY, WASTES, WASTES, WASTES, WASTES, WASTES])
        .battlefield(P1, &[CREATURE])
        .actions(&[
            ME.activates(BOWLS, 0),
            ME.deciding(DecisionKind::Mode, 3),
            mode(1),
            Resolve,
            THEM.tapped(CREATURE, 1),
            ME.activates(KEY, 0),
            ME.targets(BOWLS),
            Resolve,
            ME.activates(BOWLS, 0),
            ME.deciding(DecisionKind::Mode, 2),
            mode(0),
            Resolve,
            THEM.has(Zone::Graveyard, CREATURE, 1),
        ]),
    Scenario::new("A bowl eaten on an earlier turn is not offered either")
        .battlefield(P0, &[BOWLS, WASTES, WASTES, props::VANILLA.card])
        .library(P0, &[WASTES; 3])
        .library(P1, &[WASTES; 3])
        .actions(&[
            ME.activates(BOWLS, 0),
            mode(1),
            Resolve,
            advance_to(3, TurnStep::PrecombatMain),
            ME.activates(BOWLS, 0),
            ME.deciding(DecisionKind::Mode, 2),
            mode(2),
            Resolve,
            ME.life(23),
        ]),
    // The mode was chosen as the ability was activated, whatever became of the ability.
    Scenario::new("A countered ability has used its mode, and no other has a target")
        .interaction(&[STIFLE, KEY])
        .battlefield(P0, &[BOWLS, KEY, WASTES, WASTES, WASTES, WASTES, WASTES])
        .battlefield(P1, &[names::ISLAND])
        .hand(P1, &[STIFLE])
        .actions(&[
            ME.activates(BOWLS, 0),
            ME.passes(),
            THEM.casts(STIFLE),
            Resolve,
            ME.controls(BOWLS, 1),
            ME.life(20),
            ME.activates(KEY, 0),
            ME.targets(BOWLS),
            Resolve,
            ME.tapped(BOWLS, 0),
            ME.can_activate(BOWLS, false),
        ]),
    Scenario::new("With the first two modes used only the third is left")
        .interaction(&[KEY])
        .battlefield(
            P0,
            &[
                BOWLS, KEY, KEY, WASTES, WASTES, WASTES, WASTES, WASTES, WASTES, WASTES, WASTES,
            ],
        )
        .battlefield(P1, &[props::VANILLA.card])
        .actions(&[
            ME.activates(BOWLS, 0),
            mode(1),
            Resolve,
            ME.activates(KEY, 0),
            ME.targets(BOWLS),
            Resolve,
            ME.activates(BOWLS, 0),
            mode(0),
            Resolve,
            ME.activates(KEY, 0),
            ME.targets(BOWLS),
            Resolve,
            ME.activates(BOWLS, 0),
            Resolve,
            ME.life(23),
            ME.has(Zone::Graveyard, BOWLS, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as that
/// card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(BOWLS, UNCHOSEN)];
