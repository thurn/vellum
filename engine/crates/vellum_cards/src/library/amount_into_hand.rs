//! "Put X cards from among them into your hand": a number of cards to take that is read as
//! the instruction applies
//! ([CR 608.2h](https://yawgatog.com/resources/magic-rules/#R6082h)): "If an effect requires
//! information from the game (such as the number of creatures on the battlefield), the answer
//! is determined only once, when the effect is applied."

use vellum_engine::Zone;
use vellum_scenario::{P0, Scenario};
use vellum_scenario_types::{ME, Resolve};

use crate::{names, props};

const STARGAZE: &str = names::STARGAZE;
const BEARS: &str = props::GREEN_CREATURE.card;
const INSTANT: &str = props::INSTANT.card;

/// With X = 2 and three cards in the library, Stargaze looks at all three, keeps two and puts
/// the third into the graveyard beside itself, and its caster loses 2 life.
pub const SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Stargaze for 2 keeps two of a library of three and loses 2 life")
            .battlefield(P0, &[names::SWAMP; 4])
            .hand(P0, &[STARGAZE])
            .library(P0, &[BEARS, INSTANT, names::ISLAND])
            .actions(&[
                ME.casts(STARGAZE),
                ME.x(2),
                Resolve,
                ME.picks(BEARS),
                ME.picks(names::ISLAND),
                ME.has(Zone::Hand, BEARS, 1),
                ME.has(Zone::Hand, names::ISLAND, 1),
                ME.has(Zone::Graveyard, INSTANT, 1),
                ME.life(18),
            ]),
    ];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(STARGAZE, SCENARIOS)];
