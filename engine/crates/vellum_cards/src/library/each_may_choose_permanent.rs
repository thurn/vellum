//! Starting with you, each player may choose a matching permanent for the following effect
//! ([`vellum_card::ChoiceEffect::EachMayChoosePermanent`]).

use vellum_card_shared::props::Prop;
use vellum_engine::Zone;
use vellum_scenario::{P0, P1, P2, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM};

use crate::names;

const DRUID: &str = names::DRUID_OF_PURIFICATION;
const ARTIFACT: &str = Prop::Artifact;
const EQUIPMENT: &str = Prop::Equipment;
const FOREST: &str = names::FOREST;

pub const SCENARIOS: &[Scenario] = &[
    Scenario::new(
        "Druid of Purification lets each player choose or decline and allows repeated choices",
    )
    .seats(3)
    .hand(P0, &[DRUID])
    .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST, ARTIFACT])
    .battlefield(P1, &[ARTIFACT, EQUIPMENT])
    .actions(&[
        ME.casts(DRUID),
        Resolve,
        Resolve,
        // Starting with P0, each player may choose an artifact or enchantment P0 doesn't control.
        // P0's own artifact is excluded. P0 picks P1's artifact, P1 declines, P2 also picks P1's
        // artifact; the union (P1's artifact) is destroyed once.
        ME.picks_up_to(ARTIFACT),
        Player(P1).done_picking(),
        Player(P2).picks_up_to(ARTIFACT),
        ME.controls(ARTIFACT, 1),
        Player(P1).controls(ARTIFACT, 0),
        Player(P1).has(Zone::Graveyard, ARTIFACT, 1),
        Player(P1).controls(EQUIPMENT, 1),
    ]),
    Scenario::new("Druid of Purification destroys the union of distinct choices simultaneously")
        .hand(P0, &[DRUID])
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST])
        .battlefield(P1, &[ARTIFACT, EQUIPMENT])
        .actions(&[
            ME.casts(DRUID),
            Resolve,
            Resolve,
            ME.picks_up_to(ARTIFACT),
            THEM.picks_up_to(EQUIPMENT),
            THEM.controls(ARTIFACT, 0),
            THEM.controls(EQUIPMENT, 0),
            THEM.has(Zone::Graveyard, ARTIFACT, 1),
            THEM.has(Zone::Graveyard, EQUIPMENT, 1),
        ]),
    Scenario::new(
        "Druid of Purification skips choices when no opposing artifact or enchantment exists",
    )
    .hand(P0, &[DRUID])
    .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST, ARTIFACT])
    .actions(&[
        ME.casts(DRUID),
        Resolve,
        Resolve,
        ME.controls(DRUID, 1),
        ME.controls(ARTIFACT, 1),
    ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(DRUID, SCENARIOS)];
