//! Reflexive triggers that carry choices, paid objects, and triggering amounts (CR 603.12,
//! CR 601.2c, CR 608.2h), positive-X artifact sacrifices, and turn life-gained target ceilings.

use crate::{names, props};
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, stack};

const EVERETH: &str = names::EVERETH_VICEROY_OF_PLUNDER;
const HURSKA: &str = names::HURSKA_SWEET_TOOTH;
const RODOLF: &str = names::RODOLF_DUSKBRINGER;
const TECHNOMANCER: &str = names::RUTHLESS_TECHNOMANCER;
const SLINZA: &str = names::SLINZA_THE_SPIKED_STAMPEDE;
const SUTINA: &str = names::SUTINA_SPEAKER_OF_THE_TAJURU;

const TREASURE: &str = "Treasure Token";

/// Evereth preserves a sacrificed Treasure's last-known subtype to gain lifelink, then carries
/// its own last-known power (and lifelink) through its dies reflexive trigger.
pub const EVERETH_TREASURE_AND_DEATH: &[Scenario] = &[
    Scenario::new(
        "Evereth sacrifices a Treasure for lifelink and deals its last-known power on death",
    )
    .interaction(&[names::GOLDHOUND, names::LIGHTNING_BOLT])
    .battlefield(
        P0,
        &[
            EVERETH,
            names::GOLDHOUND,
            props::ARTIFACT.card,
            names::SWAMP,
            names::SWAMP,
            names::MOUNTAIN,
            names::MOUNTAIN,
        ],
    )
    .hand(P0, &[names::LIGHTNING_BOLT])
    .actions(&[
        // Sacrifice the Treasure (Goldhound) to Evereth for +1/+1 and lifelink.
        ME.activates(EVERETH, 0),
        ME.picks(names::GOLDHOUND),
        Resolve,
        ME.counters(EVERETH, CounterKind::PlusOne, 1),
        // Kill Evereth (3/3) with Lightning Bolt, then pay {1}{B/R} for the reflexive trigger.
        ME.casts(names::LIGHTNING_BOLT),
        ME.targets(EVERETH),
        Resolve,
        Resolve,
        ME.yes(),
        Resolve,
        ME.life(23),
        THEM.life(17),
    ]),
    Scenario::new("Evereth declining {1}{B/R} deals no damage")
        .interaction(&[names::LIGHTNING_BOLT])
        .battlefield(
            P0,
            &[EVERETH, names::SWAMP, names::MOUNTAIN, names::MOUNTAIN],
        )
        .hand(P0, &[names::LIGHTNING_BOLT])
        .actions(&[
            ME.casts(names::LIGHTNING_BOLT),
            ME.targets(EVERETH),
            Resolve,
            Resolve,
            ME.no(),
            stack(0),
            THEM.life(20),
        ]),
];

/// Hurska carries the triggering life-gain amount into its reflexive pump, and declining the
/// hybrid payment skips the reflexive trigger.
pub const HURSKA_LIFE_GAIN: &[Scenario] = &[
    Scenario::new("Hurska carries the amount of life gained into its reflexive pump")
        .interaction(&[names::REVITALIZE])
        .battlefield(
            P0,
            &[
                HURSKA,
                props::VANILLA.card,
                names::PLAINS,
                names::PLAINS,
                names::FOREST,
            ],
        )
        .hand(P0, &[names::REVITALIZE])
        .library(P0, &[names::PLAINS])
        .actions(&[
            ME.casts(names::REVITALIZE),
            Resolve,
            Resolve,
            ME.yes(),
            ME.targets(props::VANILLA.card),
            Resolve,
            ME.life(23),
            ME.pt(props::VANILLA.card, 5, 4),
        ]),
    Scenario::new("Hurska declining {G/W} does not trigger the reflexive pump")
        .interaction(&[names::REVITALIZE])
        .battlefield(
            P0,
            &[
                HURSKA,
                props::VANILLA.card,
                names::PLAINS,
                names::PLAINS,
                names::FOREST,
            ],
        )
        .hand(P0, &[names::REVITALIZE])
        .library(P0, &[names::PLAINS])
        .actions(&[
            ME.casts(names::REVITALIZE),
            Resolve,
            Resolve,
            ME.no(),
            stack(0),
            ME.life(23),
            ME.pt(props::VANILLA.card, 2, 1),
        ]),
];

/// Rodolf uses total life gained this turn as the mana-value ceiling for its reflexive return.
pub const RODOLF_END_STEP: &[Scenario] = &[Scenario::new(
    "Rodolf returns a creature card with mana value at most life gained this turn",
)
.battlefield(P0, &[RODOLF, names::PLAINS, names::SWAMP])
.graveyard(P0, &[props::VANILLA.card])
.actions(&[
    ME.attacks_with(RODOLF),
    ME.yes(),
    Resolve,
    ME.life(24),
    ME.controls(props::VANILLA.card, 1),
])];

/// Ruthless Technomancer enforces positive X when sacrificing artifacts and still creates
/// Treasures when a replacement effect exiles the sacrificed creature instead of dying.
pub const TECHNOMANCER_SACRIFICE: &[Scenario] = &[
    Scenario::new("Ruthless Technomancer cannot choose X = 0 and offers only positive X values")
        .battlefield(
            P0,
            &[
                TECHNOMANCER,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                props::ARTIFACT.card,
                props::ARTIFACT.card,
            ],
        )
        .graveyard(P0, &[names::ORNITHOPTER])
        .actions(&[
            // With X = 0 forbidden and 2 artifacts, only X = 1 and X = 2 (2 options) are offered.
            ME.activates(TECHNOMANCER, 1),
            ME.deciding(DecisionKind::X, 2),
            ME.x(1),
            Resolve,
            ME.controls(names::ORNITHOPTER, 1),
            ME.has(Zone::Graveyard, props::ARTIFACT.card, 1),
        ]),
    Scenario::new("Ruthless Technomancer returns a creature with power X or less for X = 2")
        .battlefield(
            P0,
            &[
                TECHNOMANCER,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                props::ARTIFACT.card,
                props::ARTIFACT.card,
                props::ARTIFACT.card,
            ],
        )
        .graveyard(P0, &[props::VANILLA.card])
        .actions(&[
            ME.activates(TECHNOMANCER, 1),
            ME.x(2),
            Resolve,
            ME.controls(props::VANILLA.card, 1),
            ME.has(Zone::Graveyard, props::ARTIFACT.card, 2),
        ]),
    Scenario::new(
        "Ruthless Technomancer creates Treasures even when Rest in Peace replaces the sacrifice",
    )
    .interaction(&[names::REST_IN_PEACE])
    .battlefield(
        P0,
        &[
            names::REST_IN_PEACE,
            props::VANILLA.card,
            names::SWAMP,
            names::SWAMP,
            names::SWAMP,
            names::SWAMP,
        ],
    )
    .hand(P0, &[TECHNOMANCER])
    .actions(&[
        ME.casts(TECHNOMANCER),
        Resolve,
        Resolve,
        ME.yes(),
        ME.has(Zone::Exile, props::VANILLA.card, 1),
        ME.controls(TREASURE, 2),
    ]),
];

/// Slinza chooses its fight target only after paying {1}{R/G}, and an intervening response that
/// removes the target makes the reflexive fight fail to resolve.
pub const SLINZA_REFLEXIVE_FIGHT: &[Scenario] = &[Scenario::new(
    "Intervening removal in response to Slinza's reflexive trigger fizzles the fight",
)
.interaction(&[names::LIGHTNING_BOLT])
.battlefield(
    P0,
    &[
        names::FOREST,
        names::FOREST,
        names::FOREST,
        names::FOREST,
        names::FOREST,
        names::FOREST,
        names::MOUNTAIN,
        names::MOUNTAIN,
    ],
)
.hand(P0, &[SLINZA, names::LIGHTNING_BOLT])
.battlefield(P1, &[props::VANILLA.card, props::FLIER.card])
.actions(&[
    ME.casts(SLINZA),
    Resolve,
    Resolve,
    ME.yes(),
    ME.targets(props::VANILLA.card),
    ME.casts(names::LIGHTNING_BOLT),
    ME.targets(props::VANILLA.card),
    Resolve,
    THEM.has(Zone::Graveyard, props::VANILLA.card, 1),
    ME.controls(SLINZA, 1),
])];

/// Sutina returns a land to fire its reflexive +1/+1 counter trigger, or declines for no trigger.
pub const SUTINA_RETURN_LAND: &[Scenario] = &[
    Scenario::new("Sutina returning a land triggers its reflexive +1/+1 counter ability")
        .battlefield(P0, &[SUTINA, props::VANILLA.card, names::FOREST])
        .actions(&[
            ME.attacks_with(SUTINA),
            ME.done_attacking(),
            Resolve,
            ME.picks_up_to(names::FOREST),
            ME.targets(props::VANILLA.card),
            Resolve,
            ME.has(Zone::Hand, names::FOREST, 1),
            ME.counters(props::VANILLA.card, CounterKind::PlusOne, 1),
        ]),
    Scenario::new("Sutina declining to return a land does not fire the reflexive trigger")
        .battlefield(P0, &[SUTINA, props::VANILLA.card, names::FOREST])
        .actions(&[
            ME.attacks_with(SUTINA),
            ME.done_attacking(),
            Resolve,
            ME.done_picking(),
            stack(0),
            ME.controls(names::FOREST, 1),
            ME.counters(props::VANILLA.card, CounterKind::PlusOne, 0),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (EVERETH, EVERETH_TREASURE_AND_DEATH),
    (HURSKA, HURSKA_LIFE_GAIN),
    (RODOLF, RODOLF_END_STEP),
    (TECHNOMANCER, TECHNOMANCER_SACRIFICE),
    (SLINZA, SLINZA_REFLEXIVE_FIGHT),
    (SUTINA, SUTINA_RETURN_LAND),
];
