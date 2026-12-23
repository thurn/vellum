//! "You may put it onto the battlefield. If you don't put it onto the battlefield, put it into
//! your hand." A card put there enters under its chooser's control
//! ([CR 110.2a](https://yawgatog.com/resources/magic-rules/#R1102a)): "If an effect instructs
//! a player to put an object onto the battlefield, that object enters the battlefield under
//! that player's control unless the effect states otherwise."

use vellum_engine::Zone;
use vellum_scenario::{P0, Scenario};
use vellum_scenario_types::{ME, Resolve};

use crate::names;

const FORERUNNER: &str = names::WHISKERVALE_FORERUNNER;
const GROWTH: &str = names::GIANT_GROWTH;
const BEARS: &str = names::GRIZZLY_BEARS;

/// On its controller's turn, Whiskervale Forerunner's valiant puts the creature card revealed
/// onto the battlefield.
pub const SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Whiskervale Forerunner puts a revealed creature onto the battlefield")
            .interaction(&[GROWTH])
            .battlefield(P0, &[FORERUNNER, names::FOREST])
            .hand(P0, &[GROWTH])
            .library(
                P0,
                &[
                    names::ISLAND,
                    BEARS,
                    names::ORNITHOPTER,
                    names::ISLAND,
                    names::ISLAND,
                    names::PLAINS,
                ],
            )
            .actions(&[
                ME.casts(GROWTH),
                Resolve,
                ME.yes(),
                ME.picks(BEARS),
                ME.yes(),
                ME.has(Zone::Battlefield, BEARS, 1),
                ME.has_cards(Zone::Hand, 0),
                Resolve,
                ME.pt(FORERUNNER, 6, 7),
            ]),
    ];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(FORERUNNER, SCENARIOS)];
