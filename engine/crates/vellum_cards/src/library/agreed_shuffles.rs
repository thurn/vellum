//! "Each player may shuffle their hand and graveyard into their library, then each player who does
//! draws seven cards": every shuffle happens before the first draw (see [CR 608.2c]), which a
//! shared library shows.
//!
//! [CR 608.2c]: https://yawgatog.com/resources/magic-rules/#R6082c

use vellum_engine::Zone;
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM};

use crate::names;

const TURTLES: &str = names::TURTLES_IN_TIME;
const ISLAND: &str = names::ISLAND;

pub const SHARED_LIBRARY: &[Scenario] =
    &[
        Scenario::new("every agreeing player shuffles into a shared library before anyone draws")
            .shared()
            .shared_library(&[])
            .battlefield(
                P0,
                &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND],
            )
            .hand(P0, &[TURTLES])
            .hand(
                P1,
                &[
                    ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
                    ISLAND, ISLAND, ISLAND, ISLAND,
                ],
            )
            .actions(&[
                ME.casts(TURTLES),
                Resolve,
                ME.yes(),
                THEM.yes(),
                ME.has_cards(Zone::Hand, 7),
                THEM.has_cards(Zone::Hand, 7),
                ME.life(20),
            ]),
    ];

pub(super) const BY_CARD: &[(&str, &[Scenario])] = &[(TURTLES, SHARED_LIBRARY)];
