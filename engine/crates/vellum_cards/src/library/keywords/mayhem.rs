//! Casting a discarded card from the graveyard for its mayhem cost ([CR 702.187b]).
//!
//! [CR 702.187b]: https://yawgatog.com/resources/magic-rules/#R702187b

use vellum_card::{Castings, FaceIx, Zone};
use vellum_scenario::{Action, Assertion, P0, Scenario};
use vellum_scenario_types::{ME, Resolve};

use crate::names;

const GOBLINOIDS: &str = names::RAGING_GOBLINOIDS;
const THRILL: &str = names::THRILL_OF_POSSIBILITY;
const NOTHING: &str = names::ONE_WITH_NOTHING;

/// The cast of Raging Goblinoids for its mayhem cost.
const MAYHEM: Action = Action::Cast {
    player: P0,
    card: GOBLINOIDS,
    face: FaceIx::FRONT,
    costs: Castings::only(0),
};

/// Whether player 0 may cast Raging Goblinoids from their graveyard now.
const fn castable(available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: P0,
        zone: Zone::Graveyard,
        card: GOBLINOIDS,
        available,
    })
}

pub const SCENARIOS: &[Scenario] = &[
    Scenario::new("Raging Goblinoids is discarded by a spell and cast for {2}{R}")
        .interaction(&[NOTHING])
        .hand(P0, &[NOTHING, GOBLINOIDS])
        .battlefield(
            P0,
            &[
                names::SWAMP,
                names::SWAMP,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .actions(&[
            ME.casts(NOTHING),
            Resolve,
            ME.has(Zone::Graveyard, GOBLINOIDS, 1),
            MAYHEM,
            Resolve,
            ME.controls(GOBLINOIDS, 1),
            ME.pt(GOBLINOIDS, 5, 4),
            ME.has(Zone::Graveyard, GOBLINOIDS, 0),
        ]),
    Scenario::new("Raging Goblinoids discarded to pay a cost is cast for its mayhem cost")
        .interaction(&[THRILL])
        .hand(P0, &[THRILL, GOBLINOIDS])
        .battlefield(P0, &[names::MOUNTAIN; 5])
        .library(P0, &[names::FOREST, names::ISLAND])
        .actions(&[
            ME.casts(THRILL),
            Resolve,
            ME.has(Zone::Graveyard, GOBLINOIDS, 1),
            MAYHEM,
            Resolve,
            ME.controls(GOBLINOIDS, 1),
        ]),
    Scenario::new("Raging Goblinoids that nobody discarded is not cast from the graveyard")
        // The instant in hand has player 0 asked what to do at all.
        .interaction(&[names::LIGHTNING_BOLT])
        .battlefield(P0, &[names::MOUNTAIN; 5])
        .hand(P0, &[names::LIGHTNING_BOLT])
        .graveyard(P0, &[GOBLINOIDS])
        .actions(&[castable(false)]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(GOBLINOIDS, SCENARIOS)];
