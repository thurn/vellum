//! [`vellum_card::ChoiceEffect::CastCounteredInExile`]: offering to cast a countered spell
//! without paying its mana cost only when the counter actually exiled it
//! ([CR 608.2g](https://yawgatog.com/resources/magic-rules/#R6082g)).

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM};

use crate::names;

const DRAGON: &str = names::TRANSCENDENT_DRAGON;
const BEARS: &str = names::GRIZZLY_BEARS;
const SMITER: &str = names::LOXODON_SMITER;

/// Transcendent Dragon counters and exiles a castable spell, offers a free cast or lets it stay
/// in exile when declined, and leaves an uncounterable spell on the stack without offering a cast.
pub const SCENARIOS: &[Scenario] = &[
    Scenario::new("Transcendent Dragon counters, exiles, and casts the countered spell for free")
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[names::ISLAND; 6])
        .hand(P0, &[DRAGON])
        .battlefield(P1, &[names::FOREST; 2])
        .hand(P1, &[BEARS])
        .actions(&[
            THEM.casts(BEARS),
            ME.casts(DRAGON),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, BEARS),
            Resolve,
            ME.controls(DRAGON, 1),
            ME.controls(BEARS, 1),
            THEM.has(Zone::Exile, BEARS, 0),
        ]),
    Scenario::new("Transcendent Dragon leaves the countered spell in exile when cast is declined")
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[names::ISLAND; 6])
        .hand(P0, &[DRAGON])
        .battlefield(P1, &[names::FOREST; 2])
        .hand(P1, &[BEARS])
        .actions(&[
            THEM.casts(BEARS),
            ME.casts(DRAGON),
            Resolve,
            ME.answers(DecisionKind::CastOffer, Pick::Pass),
            ME.controls(DRAGON, 1),
            ME.controls(BEARS, 0),
            THEM.has(Zone::Exile, BEARS, 1),
        ]),
    Scenario::new("Transcendent Dragon does not exile or cast an uncounterable spell")
        .at(2, P1, TurnStep::PrecombatMain)
        .interaction(&[SMITER])
        .battlefield(P0, &[names::ISLAND; 6])
        .hand(P0, &[DRAGON])
        .battlefield(P1, &[names::FOREST, names::PLAINS, names::FOREST])
        .hand(P1, &[SMITER])
        .actions(&[
            THEM.casts(SMITER),
            ME.casts(DRAGON),
            Resolve,
            Resolve,
            ME.controls(DRAGON, 1),
            THEM.controls(SMITER, 1),
            THEM.has(Zone::Exile, SMITER, 0),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(DRAGON, SCENARIOS)];
