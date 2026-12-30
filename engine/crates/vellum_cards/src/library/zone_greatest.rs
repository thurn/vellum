//! The greatest value over objects in two zones at once: "creatures you control and creature
//! cards in your graveyard" and "a commander you own on the battlefield or in the command zone",
//! 0 when the two together hold nothing.

use vellum_engine::TurnStep;
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{GameFormat, ME, Resolve, THEM, advance_to};

use crate::names;

const BEARS: &str = names::GRIZZLY_BEARS;
const ELEMENTAL: &str = names::AIR_ELEMENTAL;
const SHIVAN: &str = names::SHIVAN_DRAGON;
const DRAGONBORN: &str = names::AMBITIOUS_DRAGONBORN;
const SKANOS: &str = names::SKANOS_DRAGONHEART;
const CLOUDKILL: &str = names::CLOUDKILL;
const GUT: &str = names::GUT_TRUE_SOUL_ZEALOT;
const OFFERING: &str = names::HARMLESS_OFFERING;
const URZA: &str = names::URZA_LORD_HIGH_ARTIFICER;
const FOREST: &str = names::FOREST;
const SWAMP: &str = names::SWAMP;
const MOUNTAIN: &str = names::MOUNTAIN;

/// Ambitious Dragonborn takes the greater of the two zones' powers, not their sum, and with
/// nothing in either enters with no counters and dies.
pub const ACROSS_ZONES: &[Scenario] = &[
    Scenario::new("Ambitious Dragonborn takes the greatest power in either zone, not the sum")
        .battlefield(P0, &[BEARS, FOREST, FOREST, FOREST, FOREST])
        .graveyard(P0, &[ELEMENTAL])
        .hand(P0, &[DRAGONBORN])
        .actions(&[ME.casts(DRAGONBORN), Resolve, ME.pt(DRAGONBORN, 4, 4)]),
    Scenario::new("Ambitious Dragonborn dies with no creature and no creature card")
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST])
        .hand(P0, &[DRAGONBORN])
        .actions(&[
            ME.casts(DRAGONBORN),
            Resolve,
            ME.has(vellum_engine::Zone::Graveyard, DRAGONBORN, 1),
        ]),
];

/// Skanos Dragonheart counts neither itself nor a creature that is no Dragon.
pub const OTHER_DRAGONS: &[Scenario] = &[
    Scenario::new("Skanos Dragonheart counts a Dragon card and no other creature")
        .interaction(&[SHIVAN])
        .battlefield(P0, &[SKANOS, ELEMENTAL])
        .graveyard(P0, &[SHIVAN])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SKANOS),
            ME.done_attacking(),
            Resolve,
            ME.pt(SKANOS, 9, 9),
        ]),
    Scenario::new("Skanos Dragonheart gets nothing with no other Dragon")
        .battlefield(P0, &[SKANOS, ELEMENTAL])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SKANOS),
            ME.done_attacking(),
            Resolve,
            ME.pt(SKANOS, 4, 4),
        ]),
];

/// Cloudkill reads a commander its caster owns even while another player controls it, and 0
/// with none.
pub const OWNED_COMMANDER: &[Scenario] = &[
    Scenario::new("Cloudkill counts a commander its caster owns and another player controls")
        .format(GameFormat::Commander)
        .interaction(&[GUT, OFFERING, URZA])
        .commander(P0, GUT)
        .command_zone(P1, &[URZA])
        .hand(P0, &[OFFERING, CLOUDKILL])
        .battlefield(
            P0,
            &[
                GUT, MOUNTAIN, MOUNTAIN, MOUNTAIN, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP,
            ],
        )
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(OFFERING),
            ME.targets(GUT),
            Resolve,
            ME.casts(CLOUDKILL),
            Resolve,
            THEM.has(vellum_engine::Zone::Graveyard, BEARS, 1),
        ]),
    Scenario::new("Cloudkill does nothing with no commander")
        .hand(P0, &[CLOUDKILL])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[BEARS])
        .actions(&[ME.casts(CLOUDKILL), Resolve, THEM.pt(BEARS, 2, 2)]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (DRAGONBORN, ACROSS_ZONES),
    (SKANOS, OTHER_DRAGONS),
    (CLOUDKILL, OWNED_COMMANDER),
];
