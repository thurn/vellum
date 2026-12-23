//! An instruction that the modes of a tiered spell share, said once before them (see
//! CR 702.183a): Vincent's Limit Break.

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, advance_to};

use crate::{names, props};

const LIMIT_BREAK: &str = names::VINCENTS_LIMIT_BREAK;
const BEARS: &str = props::GREEN_CREATURE.card;
const BOLT: &str = names::LIGHTNING_BOLT;

/// Whichever tier is chosen, the creature gains the ability the lead-in says and has the base
/// power and toughness of that tier, both until end of turn.
pub(super) const SHARED: &[Scenario] = &[
    Scenario::new("the chosen tier sets the base power and toughness, and the creature returns")
        .interaction(&[BOLT])
        .battlefield(
            P0,
            &[
                BEARS,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::MOUNTAIN,
            ],
        )
        .hand(P0, &[LIMIT_BREAK, BOLT])
        .actions(&[
            ME.casts(LIMIT_BREAK),
            ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
            Resolve,
            ME.tapped(names::SWAMP, 3),
            ME.pt(BEARS, 5, 2),
            ME.casts(BOLT),
            ME.targets(BEARS),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            Resolve,
            ME.controls(BEARS, 1),
            ME.tapped(BEARS, 1),
            ME.pt(BEARS, 2, 2),
        ]),
    Scenario::new("the first tier's power and toughness and the ability end with the turn")
        .interaction(&[BOLT])
        .battlefield(P0, &[BEARS, names::SWAMP, names::SWAMP, names::MOUNTAIN])
        .hand(P0, &[LIMIT_BREAK, BOLT])
        .actions(&[
            ME.casts(LIMIT_BREAK),
            ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
            Resolve,
            ME.pt(BEARS, 3, 2),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(3, TurnStep::PrecombatMain),
            ME.pt(BEARS, 2, 2),
            ME.casts(BOLT),
            ME.targets(BEARS),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
        ]),
];
