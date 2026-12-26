//! A copy of a card cast as a spell can be countered (see CR 707.12). It is still
//! not represented by a Magic card (see CR 108.2).

use vellum_cards::{
    CARDS,
    names::{
        COUNTERSPELL, GARTH_ONE_EYE, ISLAND, MOUNTAIN, SHIVAN_DRAGON, SYR_KONRAD_THE_GRIM as KONRAD,
    },
};
use vellum_engine::DecisionKind;
use vellum_scenario::prelude::{ME, P0, P1, Resolve, Scenario, THEM};
use vellum_scenario_types::stack;

/// The library tests a copy made on the stack. For a copy cast with a mana cost,
/// the `XMage` script cannot target the copy and Forge deals damage for it.
#[test]
fn countering_a_cast_copy_puts_no_creature_card_into_a_graveyard() {
    const SCENARIO: Scenario =
        Scenario::new("Countering a cast copy of Shivan Dragon puts no card into the graveyard")
            .interaction(&[GARTH_ONE_EYE])
            .battlefield(
                P0,
                &[
                    GARTH_ONE_EYE,
                    MOUNTAIN,
                    MOUNTAIN,
                    MOUNTAIN,
                    MOUNTAIN,
                    MOUNTAIN,
                    MOUNTAIN,
                ],
            )
            .battlefield(P1, &[KONRAD, ISLAND, ISLAND])
            .hand(P1, &[COUNTERSPELL])
            .actions(&[
                ME.activates(GARTH_ONE_EYE, 0),
                Resolve,
                ME.chooses_card_to_copy(SHIVAN_DRAGON),
                ME.chooses(DecisionKind::CastOffer, SHIVAN_DRAGON),
                THEM.casts(COUNTERSPELL),
                stack(0),
                ME.controls(SHIVAN_DRAGON, 0),
                ME.life(20),
            ]);
    vellum_scenario::run(&CARDS, &SCENARIO).unwrap();
    vellum_scenario::plays_alike_in_both_layouts(&CARDS, &SCENARIO).unwrap();
}
