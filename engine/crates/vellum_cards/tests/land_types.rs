//! Land subtypes as seen by effects that inspect cards outside the battlefield, and layer-4
//! dependency ordering for land-type-setting effects.

use vellum_cards::{CARDS, names};
use vellum_engine::card::{Colors, Subtype};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::Live;
use vellum_scenario::prelude::{ME, P0, P1, Resolve, Scenario, THEM, advance_to};

#[test]
fn lithoforming_picks_individual_tokens_from_a_stack() {
    let (_, scenarios) = vellum_cards::library::by_card()
        .find(|(card, _)| *card == names::NAHIRIS_LITHOFORMING)
        .expect("Lithoforming has public scenarios");
    let scenario = scenarios
        .iter()
        .find(|scenario| {
            scenario.name == "Lithoforming can sacrifice two of three identical land tokens"
        })
        .expect("Lithoforming has a scenario with identical land tokens");
    let batching = vellum_scenario::plays_alike_with_batches(&CARDS, scenario)
        .expect("both individual token picks must be available");
    assert_eq!(
        batching,
        vellum_scenario::Batching::Alike,
        "the scenario must exercise a token stack"
    );
}

#[test]
fn yavimaya_adds_forest_only_on_the_battlefield() {
    let scenario = Scenario::new("Yavimaya and Plains in several zones")
        .battlefield(P0, &[names::YAVIMAYA_CRADLE_OF_GROWTH, names::PLAINS])
        .graveyard(
            P0,
            &[
                names::YAVIMAYA_CRADLE_OF_GROWTH,
                names::PLAINS,
                names::FOREST,
            ],
        )
        .library(
            P0,
            &[
                names::YAVIMAYA_CRADLE_OF_GROWTH,
                names::PLAINS,
                names::FOREST,
            ],
        )
        .hand(P0, &[names::ISLAND]);
    let mut game = Live::new(&CARDS, &scenario).unwrap();
    game.position(ME.plays(names::ISLAND)).unwrap();

    let state = game.state();
    for &slot in state.battlefield() {
        assert!(state.has_subtype(game.table(), slot, Subtype::Forest));
    }
    for &slot in state.graveyard(P0).iter().chain(state.library(P0)) {
        assert_eq!(
            state.has_subtype(game.table(), slot, Subtype::Forest),
            game.name(slot) == names::FOREST,
            "{} in {:?}",
            game.name(slot),
            state.object(slot).zone(),
        );
    }
}

/// Even when Blood Moon enters before Life and Limb, Blood Moon depends on Life and Limb in
/// layer 4 (CR 613.8a, CR 613.8b), so all of Life and Limb's layer-4 modifications apply
/// before Blood Moon sets the Saproling token's land type to Mountain and removes Forest
/// (CR 305.7). Both `XMage` and Forge disagree with CR 613.8a here, so this lives as a native
/// integration test rather than an oracle-checked library scenario.
#[test]
fn blood_moon_before_life_and_limb_turns_saproling_into_mountain() {
    const SCENARIO: Scenario =
        Scenario::new("Blood Moon before Life and Limb turns a Saproling token into a Mountain")
            .interaction(&[names::LIFE_AND_LIMB, names::JADE_MAGE])
            .battlefield(
                P0,
                &[
                    names::BLOOD_MOON,
                    names::JADE_MAGE,
                    names::FOREST,
                    names::FOREST,
                    names::FOREST,
                    names::FOREST,
                    names::FOREST,
                    names::FOREST,
                    names::FOREST,
                ],
            )
            .hand(P0, &[names::LIFE_AND_LIMB, names::LIGHTNING_BOLT])
            .library(P0, &[names::FOREST; 3])
            .library(P1, &[names::FOREST; 3])
            .actions(&[
                ME.casts(names::LIFE_AND_LIMB),
                Resolve,
                ME.activates(names::JADE_MAGE, 0),
                Resolve,
                ME.controls("Saproling Token", 1),
                ME.colored(Zone::Battlefield, "Saproling Token", Colors::GREEN),
                ME.has_subtype("Saproling Token", Subtype::Mountain, true),
                ME.has_subtype("Saproling Token", Subtype::Forest, false),
                ME.has_subtype("Saproling Token", Subtype::Saproling, true),
                ME.token_pt("Saproling Token", 1, 1),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.answers(DecisionKind::Attacker, vellum_scenario_types::Pick::Done),
                advance_to(3, TurnStep::PrecombatMain),
                ME.casts(names::LIGHTNING_BOLT),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(17),
            ]);
    vellum_scenario::run(&CARDS, &SCENARIO).unwrap();
    vellum_scenario::plays_alike_in_both_layouts(&CARDS, &SCENARIO).unwrap();
}

/// With both Dryad Arbor and a Saproling token on the battlefield, Blood Moon and Life and
/// Limb depend on each other in layer 4 (CR 613.8a), forming a dependency loop broken by
/// timestamp order (CR 613.8b). When Blood Moon has the earlier timestamp, Blood Moon turns
/// Dryad Arbor into a Mountain (no longer a Forest) and does not affect the Saproling token,
/// and all of Life and Limb's layer-4 parts then apply together to the Saproling token.
#[test]
fn blood_moon_and_life_and_limb_loop_applies_in_timestamp_order() {
    const SCENARIO: Scenario = Scenario::new(
        "Blood Moon before Life and Limb with Dryad Arbor and a Saproling token breaks loop by timestamp",
    )
    .interaction(&[names::LIFE_AND_LIMB, names::JADE_MAGE, names::DRYAD_ARBOR])
    .battlefield(
        P0,
        &[
            names::BLOOD_MOON,
            names::DRYAD_ARBOR,
            names::JADE_MAGE,
            names::FOREST,
            names::FOREST,
            names::FOREST,
            names::FOREST,
            names::FOREST,
            names::FOREST,
            names::FOREST,
        ],
    )
    .hand(P0, &[names::LIFE_AND_LIMB])
    .library(P0, &[names::FOREST; 3])
    .library(P1, &[names::FOREST; 3])
    .actions(&[
        ME.casts(names::LIFE_AND_LIMB),
        Resolve,
        ME.activates(names::JADE_MAGE, 0),
        Resolve,
        ME.has_subtype(names::DRYAD_ARBOR, Subtype::Mountain, true),
        ME.has_subtype(names::DRYAD_ARBOR, Subtype::Forest, false),
        ME.has_subtype("Saproling Token", Subtype::Forest, true),
        ME.has_subtype("Saproling Token", Subtype::Mountain, false),
        ME.has_subtype("Saproling Token", Subtype::Saproling, true),
    ]);
    vellum_scenario::run(&CARDS, &SCENARIO).unwrap();
}

#[test]
fn a_cavern_that_chose_no_type_pays_for_no_creature_spell() {
    // The setup puts the Cavern onto the battlefield, so it chose no creature type, as a
    // land that became a copy of one has none. Shapesharer is a changeling.
    use vellum_cards::{CARDS, names};
    use vellum_scenario::{Action, Live, P0, Scenario};
    let offered = |board: &'static [&'static str]| {
        let scenario = Scenario::new("A changeling and a Cavern with no chosen type")
            .battlefield(P0, board)
            .hand(P0, &[names::SHAPESHARER]);
        let mut live = Live::new(&CARDS, &scenario).unwrap();
        let Ok(vellum_engine::Step::Decide(d)) = live.position(Action::pass(P0)) else {
            panic!("P0 has priority");
        };
        live.picks(&d)
            .iter()
            .any(|(_, a)| matches!(a, Action::Cast { .. }))
    };
    let island = offered(&[names::CAVERN_OF_SOULS, names::ISLAND]);
    assert!(island, "the Island pays the blue");
    let mountain = offered(&[names::CAVERN_OF_SOULS, names::MOUNTAIN]);
    assert!(!mountain, "only the Cavern could pay it");
}
