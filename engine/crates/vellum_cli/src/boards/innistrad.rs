//! Trigger and token recordings with public changes on both sides of the table.

use vellum_card_names::names::{
    ANGEL_OF_DELIVERANCE, BRAINSTORM, BREAKNECK_RIDER, CONTROL_MAGIC, DRYAD_ARBOR,
    ERDWAL_ILLUMINATOR, FLAMESCROLL_CELEBRANT, GRIZZLY_BEARS, HILL_GIANT, ISLAND, LEONIN_SCIMITAR,
    MAGNIFYING_GLASS, MASKWOOD_NEXUS, PONDER, RELMS_SKETCHING, TORMODS_CRYPT,
    TOVOLAR_DIRE_OVERLORD,
};
use vellum_engine::TurnStep;
use vellum_engine::state::CounterKind;
use vellum_scenario::prelude::{ME, Resolve, THEM, advance_to};
use vellum_scenario::{P0, P1, Permanent, Scenario};

use super::shorthand::LANDS;

const CLUE: &str = "Clue Token";

const ANGEL: Scenario = Scenario::new("delirium-three")
    .at(3, P0, TurnStep::PrecombatMain)
    .library(P0, LANDS)
    .library(P1, LANDS);

pub(super) const INNISTRAD: &[Scenario] = &[
    // Dryad Arbor supplies two types. A second land does not supply a fourth.
    ANGEL
        .battlefield(P0, &[ANGEL_OF_DELIVERANCE, ISLAND])
        .graveyard(P0, &[DRYAD_ARBOR, ISLAND, BRAINSTORM])
        .battlefield(P1, &[GRIZZLY_BEARS, HILL_GIANT])
        .actions(&[ME.attacks_with(ANGEL_OF_DELIVERANCE)]),
    // Only the controller has four types. The owner empties that graveyard
    // after the target is chosen, so both opposing creatures survive the trigger.
    ANGEL
        .titled("delirium-response")
        .battlefield(P0, &[ISLAND; 4])
        .hand(P0, &[CONTROL_MAGIC])
        .graveyard(P0, &[DRYAD_ARBOR, BRAINSTORM, PONDER])
        .battlefield(
            P1,
            &[
                ANGEL_OF_DELIVERANCE,
                GRIZZLY_BEARS,
                HILL_GIANT,
                TORMODS_CRYPT,
            ],
        )
        .actions(&[
            ME.casts(CONTROL_MAGIC),
            ME.targets(ANGEL_OF_DELIVERANCE),
            advance_to(5, TurnStep::BeginningOfCombat),
            ME.attacks_with(ANGEL_OF_DELIVERANCE),
            advance_to(5, TurnStep::CombatDamage),
            ME.targets(HILL_GIANT),
            THEM.activates(TORMODS_CRYPT, 0),
            THEM.targets_player(ME),
        ]),
    // The two Illuminators each investigate once. Copy one of the three Clues, then
    // spend the last two mana on one draw. The other three remain, now unaffordable.
    Scenario::new("investigate-copy")
        .at(3, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[ISLAND; 10])
        .permanents(
            P0,
            &[
                Permanent::new(MAGNIFYING_GLASS),
                Permanent::new(ERDWAL_ILLUMINATOR),
                Permanent::new(ERDWAL_ILLUMINATOR),
            ],
        )
        .hand(P0, &[RELMS_SKETCHING])
        .battlefield(P1, &[GRIZZLY_BEARS, ISLAND])
        .library(P0, LANDS)
        .library(P1, LANDS)
        .actions(&[
            ME.activates(MAGNIFYING_GLASS, 1),
            Resolve,
            Resolve,
            Resolve,
            ME.casts(RELMS_SKETCHING),
            ME.targets(CLUE),
            Resolve,
            ME.activates(CLUE, 0),
        ]),
    // The spell prevents a natural upkeep transformation. The Nexus makes the Celebrant
    // eligible for Tovolar's instruction, but its other face is an instant. Only the original
    // Rider turns over here. The token copy waits for the next spell-free upkeep.
    Scenario::new("transform-copy")
        .at(3, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[ISLAND; 4])
        .hand(P0, &[RELMS_SKETCHING])
        .battlefield(
            P1,
            &[
                MASKWOOD_NEXUS,
                TOVOLAR_DIRE_OVERLORD,
                FLAMESCROLL_CELEBRANT,
                BREAKNECK_RIDER,
            ],
        )
        .library(P0, LANDS)
        .library(P1, LANDS)
        .actions(&[
            ME.casts(RELMS_SKETCHING),
            ME.targets(BREAKNECK_RIDER),
            advance_to(4, TurnStep::Upkeep),
            THEM.picks_up_to(FLAMESCROLL_CELEBRANT),
            THEM.picks_up_to(BREAKNECK_RIDER),
            THEM.done_picking(),
        ]),
    // Equipping casts no spell. On the opponent's upkeep the two triggers resolve
    // separately, and the tapped Rider keeps its counter and Equipment as it changes.
    Scenario::new("upkeep-transform")
        .at(3, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[LEONIN_SCIMITAR, ISLAND])
        .permanents(
            P0,
            &[Permanent::new(BREAKNECK_RIDER)
                .tapped()
                .counters(CounterKind::PlusOne, 1)],
        )
        .battlefield(P1, &[BREAKNECK_RIDER, GRIZZLY_BEARS, ISLAND])
        .library(P0, LANDS)
        .library(P1, LANDS)
        .actions(&[
            ME.activates(LEONIN_SCIMITAR, 1),
            ME.targets(BREAKNECK_RIDER),
        ]),
];
