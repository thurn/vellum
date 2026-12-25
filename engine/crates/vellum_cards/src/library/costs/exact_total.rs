//! "Exile one or more other artifacts you control with total mana value X": X is announced before
//! the target, and the artifacts exiled come to it exactly (see [CR 601.2b]): "the player
//! announces the value of that variable."
//!
//! [CR 601.2b]: https://yawgatog.com/resources/magic-rules/#R6012b

use crate::{names, props};
use vellum_engine::Zone;
use vellum_scenario::{P0, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve};

pub(super) const FOUNDRY: &str = names::FABRICATION_FOUNDRY;
/// Two artifacts with mana value 1.
const HOLE: &str = props::ARTIFACT.card;
const SCIMITAR: &str = props::EQUIPMENT.card;
/// An artifact with mana value 0.
const THOPTER: &str = props::COLORLESS_CREATURE.card;
/// Artifacts with mana value 1, 2 and 4.
const SPELLBOMB: &str = names::AETHER_SPELLBOMB;
const VEHICLE: &str = names::SKY_SKIFF;
const ROD: &str = names::ROD_OF_RUIN;
/// An artifact with mana value 2 that makes the mana it is exiled for.
const STONE: &str = names::MIND_STONE;
/// "{T}, Sacrifice this artifact: Add one mana of any color.", with mana value 0.
const PETAL: &str = names::LOTUS_PETAL;

pub const EXILE_TOTAL_X: &[Scenario] = &[
    Scenario::new("Two artifacts with total mana value X return a card with mana value X")
        .interaction(&[SPELLBOMB, VEHICLE, ROD])
        .battlefield(
            P0,
            &[
                FOUNDRY,
                HOLE,
                SCIMITAR,
                THOPTER,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .graveyard(P0, &[SPELLBOMB, VEHICLE, ROD])
        .actions(&[
            ME.activates(FOUNDRY, 1),
            ME.x(2),
            ME.targets(VEHICLE),
            ME.picks_up_to(SCIMITAR),
            ME.done_picking(),
            ME.has(Zone::Exile, SCIMITAR, 1),
            ME.has(Zone::Exile, HOLE, 1),
            ME.controls(THOPTER, 1),
            ME.tapped(FOUNDRY, 1),
            Resolve,
            ME.controls(VEHICLE, 1),
            ME.has(Zone::Graveyard, SPELLBOMB, 1),
        ]),
    Scenario::new("An artifact with mana value 0 may be exiled beside the ones that make up X")
        .interaction(&[SPELLBOMB])
        .battlefield(
            P0,
            &[
                FOUNDRY,
                SCIMITAR,
                THOPTER,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .graveyard(P0, &[SPELLBOMB])
        .actions(&[
            ME.activates(FOUNDRY, 1),
            ME.picks_up_to(THOPTER),
            ME.has(Zone::Exile, SCIMITAR, 1),
            ME.has(Zone::Exile, THOPTER, 1),
            Resolve,
            ME.controls(SPELLBOMB, 1),
        ]),
    Scenario::new("X may be 0, and an artifact with mana value 0 is exiled")
        .battlefield(
            P0,
            &[
                FOUNDRY,
                SCIMITAR,
                THOPTER,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .graveyard(P0, &[THOPTER, SCIMITAR])
        .actions(&[
            ME.activates(FOUNDRY, 1),
            ME.x(0),
            ME.has(Zone::Exile, THOPTER, 1),
            ME.controls(SCIMITAR, 1),
            Resolve,
            ME.controls(THOPTER, 1),
            ME.has(Zone::Graveyard, THOPTER, 0),
        ]),
    Scenario::new("No artifact card has mana value X or less for any total")
        .interaction(&[VEHICLE, ROD])
        .battlefield(
            P0,
            &[
                FOUNDRY,
                SCIMITAR,
                VEHICLE,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .graveyard(P0, &[ROD])
        // A land to play, so that the player is asked what to do.
        .hand(P0, &[names::PLAINS])
        .actions(&[ME.can_activate(FOUNDRY, false)]),
    Scenario::new("The Foundry can't be exiled for its own ability")
        .battlefield(P0, &[FOUNDRY, names::PLAINS, names::PLAINS, names::PLAINS])
        .graveyard(P0, &[THOPTER])
        .hand(P0, &[names::PLAINS])
        .actions(&[ME.can_activate(FOUNDRY, false)]),
    Scenario::new("An artifact tapped for the mana is then exiled")
        .interaction(&[STONE, SPELLBOMB])
        .battlefield(P0, &[FOUNDRY, STONE, names::PLAINS, names::PLAINS])
        .graveyard(P0, &[SPELLBOMB])
        .actions(&[
            ME.activates(FOUNDRY, 1),
            ME.has(Zone::Exile, STONE, 1),
            Resolve,
            ME.controls(SPELLBOMB, 1),
        ]),
    Scenario::new("A tapped artifact is exiled as well as an untapped one")
        .permanents(
            P0,
            &[
                Permanent::new(FOUNDRY),
                Permanent::new(SCIMITAR).tapped(),
                Permanent::new(names::PLAINS),
                Permanent::new(names::PLAINS),
                Permanent::new(names::PLAINS),
            ],
        )
        .graveyard(P0, &[HOLE])
        .actions(&[
            ME.activates(FOUNDRY, 1),
            ME.has(Zone::Exile, SCIMITAR, 1),
            Resolve,
            ME.controls(HOLE, 1),
        ]),
    // The Petal pays for {2}{W} with the two Plains, so it is not there to be the artifact with
    // mana value 0, and X is 1.
    Scenario::new("An artifact sacrificed for the mana can't be exiled too")
        .interaction(&[PETAL])
        .battlefield(
            P0,
            &[FOUNDRY, PETAL, SCIMITAR, names::PLAINS, names::PLAINS],
        )
        .graveyard(P0, &[THOPTER])
        .actions(&[
            ME.activates(FOUNDRY, 1),
            ME.has(Zone::Graveyard, PETAL, 1),
            ME.has(Zone::Exile, SCIMITAR, 1),
            Resolve,
            ME.controls(THOPTER, 1),
        ]),
];
