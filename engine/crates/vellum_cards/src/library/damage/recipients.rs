//! What is dealt damage and what isn't: a shield on one creature against colorless sources, and
//! instructions about what was dealt damage "this way".

use vellum_engine::Zone;
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM};

use crate::names;

const FOCUS_SPELL: &str = names::LITHOMANCERS_FOCUS;
const SPIKE_SPELL: &str = names::SERPENTINE_SPIKE;
const ARROWS_CARD: &str = names::PATHWAY_ARROWS;

/// 1/1 and blue: a 3/3 under the Focus.
const SORCERER: &str = names::PRODIGAL_SORCERER;
/// A colorless artifact that deals 1 damage.
const ROD: &str = names::ROD_OF_RUIN;
/// A colorless instant: 2 damage to each creature.
const RETURN: &str = names::KOZILEKS_RETURN;
/// A colorless creature with devoid, 3/1.
const DRONE: &str = names::NETTLE_DRONE;
const BOLT: &str = names::LIGHTNING_STRIKE;
const SHOCK: &str = names::SHOCK;
const SHIFT: &str = names::CLOUDSHIFT;
const ANGEL: &str = names::SERRA_ANGEL;
const BEARS: &str = names::GRIZZLY_BEARS;
/// A colorless 2/2.
const MYR: &str = names::PALLADIUM_MYR;
/// A colorless 1/1.
const MEMNITE: &str = names::MEMNITE;

const PLAINS: &str = names::PLAINS;
const MOUNTAIN: &str = names::MOUNTAIN;

/// The shield holds against every colorless source for the turn and against nothing else, and
/// does not follow the creature to a new object.
pub const FOCUS: &[Scenario] = &[
    Scenario::new("Lithomancer's Focus prevents damage from two colorless sources")
        .interaction(&[SORCERER, ROD, RETURN])
        .battlefield(
            P0,
            &[
                SORCERER, ROD, PLAINS, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .hand(P0, &[FOCUS_SPELL, RETURN])
        .actions(&[
            ME.casts(FOCUS_SPELL),
            Resolve,
            ME.activates(ROD, 0),
            ME.targets(SORCERER),
            Resolve,
            ME.casts(RETURN),
            Resolve,
            ME.controls(SORCERER, 1),
        ]),
    Scenario::new("Lithomancer's Focus lets a red source's damage through")
        .interaction(&[SORCERER, BOLT])
        .battlefield(P0, &[SORCERER, PLAINS, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[FOCUS_SPELL, BOLT])
        .actions(&[
            ME.casts(FOCUS_SPELL),
            Resolve,
            ME.casts(BOLT),
            ME.targets(SORCERER),
            Resolve,
            ME.has(Zone::Graveyard, SORCERER, 1),
        ]),
    Scenario::new("Lithomancer's Focus does not shield a creature that was blinked")
        .interaction(&[SORCERER, ROD, SHIFT])
        .battlefield(
            P0,
            &[SORCERER, ROD, PLAINS, PLAINS, MOUNTAIN, MOUNTAIN, MOUNTAIN],
        )
        .hand(P0, &[FOCUS_SPELL, SHIFT])
        .actions(&[
            ME.casts(FOCUS_SPELL),
            Resolve,
            ME.casts(SHIFT),
            Resolve,
            ME.activates(ROD, 0),
            ME.targets(SORCERER),
            Resolve,
            ME.has(Zone::Graveyard, SORCERER, 1),
        ]),
];

/// An illegal target leaves the other two their own amounts, "exile it instead" lasts the turn,
/// and a creature whose damage was all prevented was not dealt damage this way.
pub const SPIKE: &[Scenario] = &[
    Scenario::new("Serpentine Spike skips a blinked target and exiles a creature that dies later")
        .interaction(&[ANGEL, SORCERER, SHIFT, SHOCK])
        .battlefield(
            P0,
            &[
                MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .hand(P0, &[SPIKE_SPELL, SHOCK])
        .battlefield(P1, &[ANGEL, BEARS, SORCERER, PLAINS])
        .hand(P1, &[SHIFT])
        .actions(&[
            ME.casts(SPIKE_SPELL),
            ME.targets(ANGEL),
            ME.targets(BEARS),
            ME.passes(),
            THEM.casts(SHIFT),
            THEM.targets(BEARS),
            Resolve,
            Resolve,
            THEM.controls(BEARS, 1),
            THEM.controls(ANGEL, 1),
            THEM.has(Zone::Exile, SORCERER, 1),
            ME.casts(SHOCK),
            ME.targets(ANGEL),
            Resolve,
            THEM.has(Zone::Exile, ANGEL, 1),
        ]),
    Scenario::new("Serpentine Spike does not exile a creature whose damage was prevented")
        .interaction(&[ANGEL, SORCERER, BOLT, FOCUS_SPELL])
        .battlefield(
            P0,
            &[
                SORCERER, PLAINS, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
                MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .hand(P0, &[FOCUS_SPELL, SPIKE_SPELL, BOLT])
        .battlefield(P1, &[ANGEL, BEARS])
        .actions(&[
            ME.casts(FOCUS_SPELL),
            ME.targets(SORCERER),
            Resolve,
            ME.casts(SPIKE_SPELL),
            ME.targets(SORCERER),
            ME.targets(BEARS),
            Resolve,
            ME.controls(SORCERER, 1),
            THEM.has(Zone::Exile, BEARS, 1),
            THEM.has(Zone::Exile, ANGEL, 1),
            ME.casts(BOLT),
            ME.targets(SORCERER),
            Resolve,
            ME.has(Zone::Graveyard, SORCERER, 1),
        ]),
];

/// The granted ability taps only a colorless creature that it actually dealt damage.
pub const ARROWS: &[Scenario] = &[
    Scenario::new("Pathway Arrows taps a colorless creature it damages")
        .interaction(&[MYR])
        .battlefield(P0, &[ARROWS_CARD, BEARS, PLAINS, PLAINS, PLAINS, PLAINS])
        .battlefield(P1, &[MYR])
        .actions(&[
            ME.activates(ARROWS_CARD, 1),
            Resolve,
            ME.activates_granted(BEARS, 0),
            ME.targets(MYR),
            Resolve,
            THEM.tapped(MYR, 1),
        ]),
    Scenario::new("Pathway Arrows leaves a green creature untapped")
        .interaction(&[ANGEL])
        .battlefield(P0, &[ARROWS_CARD, BEARS, PLAINS, PLAINS, PLAINS, PLAINS])
        .battlefield(P1, &[ANGEL])
        .actions(&[
            ME.activates(ARROWS_CARD, 1),
            Resolve,
            ME.activates_granted(BEARS, 0),
            ME.targets(ANGEL),
            Resolve,
            THEM.tapped(ANGEL, 0),
            ME.tapped(BEARS, 1),
        ]),
    Scenario::new("Pathway Arrows leaves a creature untapped when its damage is prevented")
        .interaction(&[MEMNITE, MYR, FOCUS_SPELL])
        .battlefield(
            P0,
            &[ARROWS_CARD, MEMNITE, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS],
        )
        .hand(P0, &[FOCUS_SPELL])
        .battlefield(P1, &[MYR])
        .actions(&[
            ME.activates(ARROWS_CARD, 1),
            Resolve,
            ME.casts(FOCUS_SPELL),
            ME.targets(MYR),
            Resolve,
            ME.activates_granted(MEMNITE, 0),
            ME.targets(MYR),
            Resolve,
            THEM.tapped(MYR, 0),
        ]),
];

/// A colorless creature with devoid is a colorless source in combat.
pub const DEVOID_SOURCE: &[Scenario] =
    &[
        Scenario::new("Lithomancer's Focus prevents combat damage from a devoid creature")
            .interaction(&[SORCERER, DRONE])
            .battlefield(P0, &[DRONE])
            .battlefield(P1, &[SORCERER, PLAINS])
            .hand(P1, &[FOCUS_SPELL])
            .actions(&[
                vellum_scenario_types::advance_to(1, vellum_engine::TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.passes(),
                ME.attacks_with(DRONE),
                THEM.passes(),
                THEM.chooses(vellum_engine::DecisionKind::Blocker, SORCERER),
                THEM.casts(FOCUS_SPELL),
                THEM.targets(SORCERER),
                Resolve,
                vellum_scenario_types::advance_to(1, vellum_engine::TurnStep::PostcombatMain),
                THEM.controls(SORCERER, 1),
                ME.has(Zone::Graveyard, DRONE, 1),
            ]),
    ];
