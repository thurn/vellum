//! A cost reduced by colored mana for each of a count
//! ([`vellum_card::SpellCost::LessManaForEach`]).

use vellum_engine::Zone;
use vellum_engine::state::CounterKind;
use vellum_scenario::{P0, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve};

use crate::names;

pub const ELUGE: &str = names::ELUGE_THE_SHORELESS_SEA;
const FLOODED: Permanent = Permanent::new(names::ISLAND).counters(CounterKind::Flood, 1);

/// Of {2}{U}, two flooded lands take {U} and then {1}. A ruling of 2024-07-26: "all of the {U} in
/// the cost are reduced first before moving on to the generic mana." The second spell costs all
/// of its {U}{U}.
pub const FIRST_SPELL: &[Scenario] =
    &[
        Scenario::new("Eluge reduces the first spell of the turn for each flooded land")
            .interaction(&[names::DIVINATION])
            .hand(P0, &[names::DIVINATION, names::DIVINATION])
            .battlefield(P0, &[ELUGE, names::ISLAND, names::ISLAND])
            .permanents(P0, &[FLOODED, FLOODED])
            .library(P0, &[names::FOREST; 5])
            .actions(&[
                ME.casts(names::DIVINATION),
                ME.tapped(names::ISLAND, 1),
                Resolve,
                ME.casts(names::DIVINATION),
                ME.tapped(names::ISLAND, 4),
                Resolve,
                ME.has(Zone::Hand, names::FOREST, 4),
            ]),
    ];
