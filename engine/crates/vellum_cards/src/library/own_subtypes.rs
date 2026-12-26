//! Characteristic-defining abilities of an object's own subtypes ([CR 604.3]):
//! "Characteristic-defining abilities function in all zones." A card that "is also a Cleric" is
//! one in a library, where an effect that reads creature types finds it.
//!
//! [CR 604.3]: https://yawgatog.com/resources/magic-rules/#R6043

use vellum_card::{Castings, FaceIx};
use vellum_engine::Zone;
use vellum_scenario::{P0, Scenario};
use vellum_scenario_types::{Action, ME, Resolve};

use crate::names;

const PARAGON: &str = names::TAJURU_PARAGON;
const PACKBEAST: &str = names::STONEWORK_PACKBEAST;

const SHARED_IN_A_LIBRARY: &[Scenario] =
    &[
        Scenario::new("a Beast that is also a Cleric is found in a library by its creature type")
            .interaction(&[PACKBEAST, names::LLANOWAR_ELVES])
            .battlefield(P0, &[names::FOREST; 5])
            .hand(P0, &[PARAGON])
            .library(P0, &[PACKBEAST, names::LLANOWAR_ELVES, names::FOREST])
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: PARAGON,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                Resolve,
                Resolve,
                ME.yes(),
                ME.picks(PACKBEAST),
                ME.has(Zone::Hand, PACKBEAST, 1),
            ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(PARAGON, SHARED_IN_A_LIBRARY)];
