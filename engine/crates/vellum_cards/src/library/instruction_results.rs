//! Instructions that read what the instruction before them did: how much mana value was
//! destroyed, how many cards were drawn and how much of a third is left
//! ([CR 608.2h](https://yawgatog.com/resources/magic-rules/#R6082h)): "If an effect requires
//! information from the game (such as the number of creatures on the battlefield), the answer
//! is determined only once, when the effect is applied."

use vellum_engine::Zone;
use vellum_engine::state::CounterKind;
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM};

use crate::{names, props};

const SLIME: &str = names::CONVERT_TO_SLIME;
const BREWING: &str = names::COMMUNAL_BREWING;
const POX: &str = names::POX;
const SCIMITAR: &str = names::LEONIN_SCIMITAR;
const MYR: &str = names::DARKSTEEL_MYR;
const ANTHEM: &str = names::GLORIOUS_ANTHEM;
const BEARS: &str = names::GRIZZLY_BEARS;
const DIVINATION: &str = names::DIVINATION;
const ARBOR: &str = names::DRYAD_ARBOR;
const IMP: &str = names::STINKWEED_IMP;
const INSTANT: &str = props::INSTANT.card;
const OOZE: &str = "Ooze Token";

const CONVERSION: &[Scenario] = &[
    Scenario::new("Convert to Slime sizes its Ooze by the mana values it destroyed")
        .interaction(&[ANTHEM, DIVINATION])
        .hand(P0, &[SLIME])
        .battlefield(
            P0,
            &[
                names::SWAMP,
                names::SWAMP,
                names::FOREST,
                names::FOREST,
                names::FOREST,
            ],
        )
        .graveyard(P0, &[INSTANT, DIVINATION, names::ISLAND, BEARS])
        .battlefield(P1, &[SCIMITAR, BEARS, ANTHEM])
        .actions(&[
            ME.casts(SLIME),
            ME.target_count(1),
            ME.target_count(1),
            ME.target_count(1),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            ME.token_pt(OOZE, 6, 6),
        ]),
    Scenario::new("Convert to Slime counts nothing for an indestructible permanent")
        .interaction(&[MYR, DIVINATION])
        .hand(P0, &[SLIME])
        .battlefield(
            P0,
            &[
                names::SWAMP,
                names::SWAMP,
                names::FOREST,
                names::FOREST,
                names::FOREST,
            ],
        )
        .graveyard(P0, &[INSTANT, DIVINATION, names::ISLAND, BEARS])
        .battlefield(P1, &[MYR, BEARS])
        .actions(&[
            ME.casts(SLIME),
            ME.target_count(1),
            ME.target_count(1),
            ME.targets(BEARS),
            Resolve,
            THEM.controls(MYR, 1),
            ME.token_pt(OOZE, 2, 2),
        ]),
];

const DREDGED: &[Scenario] =
    &[
        Scenario::new("Communal Brewing counts no counter for a draw that was dredged")
            .interaction(&[IMP])
            .hand(P0, &[BREWING])
            .battlefield(P0, &[names::FOREST, names::FOREST, names::FOREST])
            .graveyard(P1, &[IMP])
            .library(P1, &[names::ISLAND; 6])
            .actions(&[
                ME.casts(BREWING),
                Resolve,
                ME.target_count(1),
                Resolve,
                THEM.picks_up_to(IMP),
                THEM.has(Zone::Hand, IMP, 1),
                ME.counters(BREWING, CounterKind::Ingredient, 1),
            ]),
    ];

const THIRDS: &[Scenario] =
    &[
        Scenario::new("Pox sacrifices a creature land before it counts lands")
            .interaction(&[ARBOR])
            .hand(P0, &[POX])
            .battlefield(P0, &[names::SWAMP; 3])
            .battlefield(P1, &[ARBOR, names::FOREST, names::FOREST])
            .hand(P1, &[names::ISLAND; 4])
            .actions(&[
                ME.casts(POX),
                Resolve,
                ME.life(13),
                THEM.life(13),
                THEM.has(Zone::Hand, names::ISLAND, 2),
                THEM.has(Zone::Graveyard, ARBOR, 1),
                THEM.controls(names::FOREST, 1),
                ME.controls(names::SWAMP, 2),
            ]),
    ];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(SLIME, CONVERSION), (BREWING, DREDGED), (POX, THIRDS)];
