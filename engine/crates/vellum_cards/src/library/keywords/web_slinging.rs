//! Scenarios for web-slinging that another card gives a spell, and for what it returned.
//!
//! [CR 702.188a](https://yawgatog.com/resources/magic-rules/#R702188a): "“Web-slinging [cost]”
//! means “You may cast this spell by paying [cost] and returning a tapped creature you control
//! to its owner’s hand rather than paying its mana cost.”"

use vellum_card::CounterKind;
use vellum_engine::Zone;
use vellum_engine::card::{Castings, FaceIx};
use vellum_scenario::{Action, P0, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve};

use crate::names;

const AMAZING: &str = names::PETER_PARKER;
const SCARLET: &str = names::SCARLET_SPIDER_BEN_REILLY;
const SENGIR: &str = names::GRANDMOTHER_SENGIR;
const GIANT: &str = names::HILL_GIANT;

/// The three lands that pay the granted {G}{W}{U}.
const GRANTED_LANDS: &[&str] = &[names::FOREST, names::PLAINS, names::ISLAND];

const fn slings(card: &'static str, costs: Castings) -> Action {
    Action::Cast {
        player: P0,
        card,
        face: FaceIx::FRONT,
        costs,
    }
}

/// Amazing Spider-Man's "Each legendary spell you cast that's one or more colors has
/// web-slinging {G}{W}{U}."
pub const GRANTED: &[Scenario] = &[
    // Grandmother Sengir's mana cost is {4}{B}, which the three lands can't pay.
    Scenario::new("a legendary spell is cast for the web-slinging another card gives it")
        .interaction(&[SENGIR])
        .battlefield(P0, GRANTED_LANDS)
        .permanents(
            P0,
            &[
                Permanent::new(AMAZING).transformed(),
                Permanent::new(GIANT).tapped(),
            ],
        )
        .hand(P0, &[SENGIR])
        .actions(&[
            slings(SENGIR, Castings::NONE.with_keyed(0)),
            Resolve,
            ME.controls(SENGIR, 1),
            ME.controls(GIANT, 0),
            ME.has(Zone::Hand, GIANT, 1),
            ME.tapped(names::FOREST, 1),
            ME.tapped(names::PLAINS, 1),
            ME.tapped(names::ISLAND, 1),
        ]),
];

/// Scarlet Spider's "If Scarlet Spider was cast using web-slinging, he enters with X +1/+1
/// counters on him, where X is the mana value of the returned creature."
pub const RETURNED: &[Scenario] = &[
    // Hill Giant costs {3}{R}, so the 4/3 enters with four counters.
    Scenario::new("a creature enters with counters for the one its web-slinging returned")
        .interaction(&[GIANT])
        .battlefield(P0, &[names::MOUNTAIN, names::FOREST])
        .permanents(P0, &[Permanent::new(GIANT).tapped()])
        .hand(P0, &[SCARLET])
        .actions(&[
            slings(SCARLET, Castings::only(0)),
            Resolve,
            ME.has(Zone::Hand, GIANT, 1),
            ME.counters(SCARLET, CounterKind::PlusOne, 4),
            ME.pt(SCARLET, 8, 7),
        ]),
];

/// This module's scenarios by the card that has the ability.
pub(super) static BY_CARD: &[(&str, &[Scenario])] = &[(AMAZING, GRANTED), (SCARLET, RETURNED)];
