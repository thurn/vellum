//! A spell whose additional cost sacrifices half of its caster's lands, rounded up
//! ([`vellum_card::CostPart::sacrifice_half_up`]). The lands are counted once, as the total cost is
//! determined ([CR 601.2f]): "Then the resulting total cost becomes “locked in.” If effects would
//! change the total cost after this time, they have no effect."
//!
//! [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f

use crate::names;
use vellum_engine::{DecisionKind, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM};

const SPLIT: &str = names::TECTONIC_SPLIT;
const ELVES: &str = names::LLANOWAR_ELVES;
const ANGEL: &str = names::ANGEL_OF_JUBILATION;
const ARBOR: &str = names::DRYAD_ARBOR;

/// Tectonic Split: "As an additional cost to cast this spell, sacrifice half the lands you control,
/// rounded up."
pub const HALF_UP: &[Scenario] = &[
    // Two of three. The opponent's lands neither count nor go.
    Scenario::new("half of three lands rounded up is two, which the caster chooses")
        .interaction(&[ELVES])
        .battlefield(
            P0,
            &[
                names::FOREST,
                names::ISLAND,
                names::MOUNTAIN,
                ELVES,
                ELVES,
                ELVES,
            ],
        )
        .battlefield(P1, &[names::PLAINS, names::PLAINS])
        .hand(P0, &[SPLIT])
        .actions(&[
            ME.casts(SPLIT),
            ME.deciding(DecisionKind::ChooseObject, 3),
            ME.picks(names::ISLAND),
            ME.deciding(DecisionKind::ChooseObject, 2),
            ME.picks(names::FOREST),
            ME.has(Zone::Graveyard, names::ISLAND, 1),
            ME.has(Zone::Graveyard, names::FOREST, 1),
            ME.controls(names::MOUNTAIN, 1),
            THEM.controls(names::PLAINS, 2),
            Resolve,
            ME.controls(SPLIT, 1),
        ]),
    Scenario::new("half of one land rounded up is that land")
        .interaction(&[ELVES])
        .battlefield(P0, &[names::FOREST, ELVES, ELVES, ELVES, ELVES, ELVES])
        .hand(P0, &[SPLIT])
        .actions(&[
            ME.casts(SPLIT),
            ME.has(Zone::Graveyard, names::FOREST, 1),
            Resolve,
            ME.controls(SPLIT, 1),
        ]),
    Scenario::new("half of no lands is none, and the cost is paid")
        .interaction(&[ELVES])
        .battlefield(P0, &[ELVES, ELVES, ELVES, ELVES, ELVES, ELVES])
        .hand(P0, &[SPLIT])
        .actions(&[
            ME.casts(SPLIT),
            ME.has_cards(Zone::Graveyard, 0),
            Resolve,
            ME.controls(SPLIT, 1),
        ]),
    // "Players can't pay life or sacrifice creatures to cast spells or activate abilities." The
    // Dryad Arbor is a land all the same, so half of three is two, and the Forests are the two.
    Scenario::new("a land that can't be sacrificed counts toward the half")
        .interaction(&[ELVES, ANGEL, ARBOR])
        .battlefield(
            P0,
            &[names::FOREST, names::FOREST, ARBOR, ELVES, ELVES, ELVES],
        )
        .battlefield(P1, &[ANGEL])
        .hand(P0, &[SPLIT])
        .actions(&[
            ME.casts(SPLIT),
            ME.has(Zone::Graveyard, names::FOREST, 2),
            ME.controls(ARBOR, 1),
        ]),
];
