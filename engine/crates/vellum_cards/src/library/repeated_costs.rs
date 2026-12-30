//! "As an additional cost to cast this spell, you may pay [cost] any number of times"
//! ([`vellum_card::CastingOption::Repeated`]): the number is announced as the spell is cast (see CR
//! 601.2b), before its targets.

use vellum_engine::{DecisionKind, Zone};
use vellum_scenario::{Action, P0, P1, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, stack};

use crate::{names, props};

/// {3}{G}, and {1}{G} any number of times.
const TASTE: &str = names::TASTE_OF_PARADISE;
/// {1}{R}, and {1}{R} or {1}{G} any number of times.
const JUSTICE: &str = names::PRIMITIVE_JUSTICE;
const FOREST: &str = names::FOREST;
const MOUNTAIN: &str = names::MOUNTAIN;
const ARTIFACT: &str = props::ARTIFACT.card;
const EQUIPMENT: &str = props::EQUIPMENT.card;

/// `ME` pays the cost asked about `n` times.
const fn times(n: u64) -> Action {
    ME.answers(DecisionKind::Mode, Pick::Number { n })
}

const LIFE: &[Scenario] =
    &[
        Scenario::new("Taste of Paradise gains 3 life for each payment and 3 more")
            .battlefield(P0, &[FOREST; 8])
            .hand(P0, &[TASTE])
            .actions(&[
                ME.casts(TASTE),
                // None, one or two: eight Forests pay {3}{G} and {1}{G} twice.
                ME.deciding(DecisionKind::Mode, 3),
                times(2),
                ME.tapped(FOREST, 8),
                Resolve,
                ME.life(29),
            ]),
    ];

const TWO_COSTS: &[Scenario] =
    &[
        Scenario::new("Primitive Justice gains life only for the green payments")
            .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, FOREST, FOREST, FOREST])
            .battlefield(P1, &[ARTIFACT, EQUIPMENT])
            .hand(P0, &[JUSTICE])
            .actions(&[
                ME.casts(JUSTICE),
                times(0),
                times(1),
                // The other artifact is then the only one left for the second target.
                ME.targets(ARTIFACT),
                stack(1),
                Resolve,
                ME.life(21),
                THEM.has(Zone::Graveyard, ARTIFACT, 1),
                THEM.has(Zone::Graveyard, EQUIPMENT, 1),
            ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(TASTE, LIFE), (JUSTICE, TWO_COSTS)];
