//! The types and attachments of a source that left the battlefield before its ability resolved
//! ([CR 608.2h]): the ability uses the object's last known information. Neither `XMage` nor Forge
//! offers Tajuru Paragon's pick once it has left. The tests below describe the other disagreements.
//!
//! [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h

use vellum_card::{Castings, FaceIx, Subtype, TurnStep};
use vellum_engine::Zone;
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::prelude::advance_to;
use vellum_scenario_types::{Action, ME, Resolve, THEM};

use crate::props::Prop;
use crate::{CARDS, names};

const PARAGON: &str = names::TAJURU_PARAGON;
const PACKBEAST: &str = names::STONEWORK_PACKBEAST;
const CHARM: &str = names::MISERY_CHARM;

#[test]
fn a_destroyed_tajuru_paragon_still_shares_its_creature_types() {
    const DESTROYED: Scenario = Scenario::new("the Paragon leaves with its trigger waiting")
        .battlefield(P0, &[names::FOREST; 5])
        .battlefield(P1, &[names::SWAMP])
        .hand(P0, &[PARAGON])
        .hand(P1, &[CHARM])
        .library(
            P0,
            &[
                PACKBEAST,
                names::LLANOWAR_ELVES,
                names::FOREST,
                names::FOREST,
            ],
        )
        .actions(&[
            Action::Cast {
                player: P0,
                card: PARAGON,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            Resolve,
            ME.passes(),
            THEM.casts(CHARM),
            THEM.chooses_form(0),
            Resolve,
            Resolve,
            ME.yes(),
            ME.picks(PACKBEAST),
            ME.has(Zone::Hand, PACKBEAST, 1),
        ]);
    vellum_scenario::run(&CARDS, &DESTROYED).unwrap_or_else(|e| panic!("{e}"));
}

/// The card in the graveyard is only a Human. Both oracles missed the draw and life
/// loss, so test the subtype that the permanent gained here (CR 608.2h).
#[test]
fn a_departed_source_keeps_its_acquired_subtype_for_its_own_ability() {
    const SLEEPER: &str = names::EVOLVED_SLEEPER;
    const STRIKE: &str = names::LIGHTNING_STRIKE;
    const SCENARIO: Scenario =
        Scenario::new("Evolved Sleeper remembers becoming a Phyrexian after it dies")
            .interaction(&[STRIKE])
            .battlefield(
                P0,
                &[
                    SLEEPER,
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                ],
            )
            .battlefield(P1, &[names::MOUNTAIN, names::MOUNTAIN])
            .hand(P1, &[STRIKE])
            .library(P0, &[names::FOREST; 3])
            .actions(&[
                ME.activates(SLEEPER, 0),
                Resolve,
                ME.activates(SLEEPER, 1),
                Resolve,
                ME.has_subtype(SLEEPER, Subtype::Phyrexian, true),
                ME.activates(SLEEPER, 2),
                THEM.casts(STRIKE),
                THEM.targets(SLEEPER),
                Resolve,
                ME.has(Zone::Graveyard, SLEEPER, 1),
                ME.has(Zone::Hand, names::FOREST, 1),
                ME.life(19),
            ]);
    vellum_scenario::plays_alike_in_both_layouts(&CARDS, &SCENARIO)
        .unwrap_or_else(|e| panic!("{e}"));
}

/// Valduk's ruling counts Auras and Equipment as they last existed (CR 608.2h).
/// With both attached, Forge made one token and `XMage` made none.
#[test]
fn a_departed_source_counts_the_aura_that_left_and_the_equipment_that_remained() {
    const VALDUK: &str = names::VALDUK_KEEPER_OF_THE_FLAME;
    const STRIKE: &str = names::LIGHTNING_STRIKE;
    const ELEMENTAL: &str = "Elemental Token";
    const SCENARIO: Scenario =
        Scenario::new("Valduk counts both the lost Aura and the Equipment after dying")
            .interaction(&[names::PACIFISM, STRIKE])
            .battlefield(
                P0,
                &[
                    VALDUK,
                    Prop::Equipment,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                ],
            )
            .battlefield(P1, &[names::MOUNTAIN, names::MOUNTAIN])
            .hand(P0, &[names::PACIFISM])
            .hand(P1, &[STRIKE])
            .actions(&[
                ME.activates(Prop::Equipment, 1),
                Resolve,
                ME.casts(names::PACIFISM),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.casts(STRIKE),
                THEM.targets(VALDUK),
                Resolve,
                ME.has(Zone::Graveyard, VALDUK, 1),
                ME.has(Zone::Graveyard, names::PACIFISM, 1),
                ME.controls(ELEMENTAL, 2),
                ME.token_pt(ELEMENTAL, 3, 1),
                ME.passes(),
                ME.done_attacking(),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.controls(ELEMENTAL, 0),
            ]);
    vellum_scenario::plays_alike_in_both_layouts(&CARDS, &SCENARIO)
        .unwrap_or_else(|e| panic!("{e}"));
}
