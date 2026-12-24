//! "Sacrifice it unless you tap an untapped permanent you control": the cost of an "unless" that
//! taps a permanent, paid as the ability resolves ([CR 118.12a]): "This means the same thing as
//! “[A player may do something else]. If [that player doesn’t], [do something].”"
//!
//! [CR 118.12a]: https://yawgatog.com/resources/magic-rules/#R11812a

use vellum_engine::Zone;
use vellum_scenario::{P0, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, stack};

use crate::names;

pub const BRIDGE: &str = names::COMMAND_BRIDGE;

const BEARS: &str = names::GRIZZLY_BEARS;

const fn played(name: &'static str) -> Scenario {
    Scenario::new(name).hand(P0, &[BRIDGE])
}

pub const UNLESS_TAP: &[Scenario] = &[
    played("Tapping a creature keeps Command Bridge")
        .battlefield(P0, &[BEARS, names::ISLAND])
        .actions(&[
            ME.plays(BRIDGE),
            Resolve,
            ME.picks_up_to(BEARS),
            ME.tapped(BEARS, 1),
            ME.tapped(names::ISLAND, 0),
            ME.controls(BRIDGE, 1),
        ]),
    played("Declining to tap a creature sacrifices Command Bridge")
        .battlefield(P0, &[BEARS])
        .actions(&[
            ME.plays(BRIDGE),
            Resolve,
            ME.done_picking(),
            ME.tapped(BEARS, 0),
            ME.has(Zone::Graveyard, BRIDGE, 1),
        ]),
    // It enters tapped, so it can't pay for itself either.
    played("Command Bridge is sacrificed when nothing its controller has is untapped")
        .permanents(P0, &[Permanent::new(BEARS).tapped()])
        .actions(&[
            ME.plays(BRIDGE),
            Resolve,
            stack(0),
            ME.has(Zone::Graveyard, BRIDGE, 1),
        ]),
];
