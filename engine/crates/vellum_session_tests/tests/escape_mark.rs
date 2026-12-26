//! Which cards a view marks as having escape, for the broken chain the table draws on
//! them, and what the text of a spell says of a way it was not cast.

use vellum_cards::names::{
    FOREST, GRIZZLY_BEARS, ISLAND, LIGHTNING_BOLT, UNDERWORLD_BREACH, URO_TITAN_OF_NATURES_WRATH,
};
use vellum_engine::card::{Castings, FaceIx};
use vellum_engine::{Observation, Seat, TurnStep};
use vellum_scenario::prelude::ME;
use vellum_scenario::{Action, P0, P1, Scenario};
use vellum_session::StopsSetting;
use vellum_session::protocol::{Moment, ObjectView, ZoneName, player_view};

const BASE: Scenario = Scenario::new("escape mark")
    .at(3, P0, TurnStep::PrecombatMain)
    .library(P0, &[FOREST; 6])
    .library(P1, &[FOREST; 6]);

fn marked(objects: &[ObjectView]) -> Vec<(ZoneName, String)> {
    (objects.iter())
        .filter(|object| object.escape)
        .filter_map(|object| Some((object.zone, object.name.clone()?)))
        .collect()
}

/// The marked cards that `viewer` sees, by zone.
fn seen(scenario: &Scenario, viewer: Seat) -> Vec<(ZoneName, String)> {
    let (table, mut state) = vellum_scenario::position(&vellum_cards::CARDS, scenario).unwrap();
    vellum_engine::rederive(&mut state, &table).unwrap();
    let observed = Observation::new(&state, viewer);
    marked(&player_view(&table, observed, Moment::Playing, StopsSetting::SMART, &[]).objects)
}

/// Only its owner sees a card in hand, and both players see a graveyard.
#[test]
fn a_card_with_printed_escape_is_marked_in_a_hand_and_in_a_graveyard() {
    let uro = |zone| (zone, URO_TITAN_OF_NATURES_WRATH.to_owned());
    let hand = BASE.hand(P0, &[URO_TITAN_OF_NATURES_WRATH, GRIZZLY_BEARS]);
    assert_eq!(seen(&hand, P0), [uro(ZoneName::Hand)]);
    assert_eq!(seen(&hand, P1), []);
    let graveyard = BASE.graveyard(P0, &[URO_TITAN_OF_NATURES_WRATH, GRIZZLY_BEARS]);
    for viewer in [P0, P1] {
        assert_eq!(seen(&graveyard, viewer), [uro(ZoneName::Graveyard)]);
    }
}

/// Underworld Breach reaches the nonland cards of its controller's graveyard alone.
#[test]
fn underworld_breach_marks_its_controllers_nonland_graveyard_cards() {
    let breach = BASE
        .battlefield(P0, &[UNDERWORLD_BREACH])
        .graveyard(P0, &[LIGHTNING_BOLT, FOREST])
        .graveyard(P1, &[GRIZZLY_BEARS]);
    for viewer in [P0, P1] {
        assert_eq!(
            seen(&breach, viewer),
            [(ZoneName::Graveyard, LIGHTNING_BOLT.to_owned())]
        );
    }
}

/// Uro cast from the hand has not escaped, and is marked on the stack for both players all the
/// same. The permanent it becomes is not.
#[test]
fn a_spell_is_marked_whichever_way_it_was_cast() {
    const CAST: Scenario = BASE
        .hand(P0, &[URO_TITAN_OF_NATURES_WRATH])
        .battlefield(P0, &[FOREST, ISLAND, ISLAND])
        .actions(&[ME.casts(URO_TITAN_OF_NATURES_WRATH), Action::Resolve]);
    let mut seen = Vec::new();
    vellum_scenario::visit(&vellum_cards::CARDS, &CAST, |table, state, _| {
        for viewer in [P0, P1] {
            let observed = Observation::new(state, viewer);
            let view = player_view(table, observed, Moment::Playing, StopsSetting::SMART, &[]);
            seen.extend(
                (view.objects.iter())
                    .filter(|object| object.name.as_deref() == Some(URO_TITAN_OF_NATURES_WRATH))
                    .map(|object| (viewer, object.zone, object.escape)),
            );
        }
    })
    .unwrap();
    for viewer in [P0, P1] {
        assert!(seen.contains(&(viewer, ZoneName::Stack, true)));
        assert!(!seen.contains(&(viewer, ZoneName::Stack, false)));
        assert!(!seen.contains(&(viewer, ZoneName::Battlefield, true)));
    }
}

/// The text of Uro on the stack, which leaves out the lines of the ways it was not cast, as
/// `viewer` reads it.
fn uros_text_on_the_stack(scenario: &Scenario, viewer: Seat) -> Vec<Option<String>> {
    let mut texts = Vec::new();
    vellum_scenario::visit(&vellum_cards::CARDS, scenario, |table, state, _| {
        let observed = Observation::new(state, viewer);
        let view = player_view(table, observed, Moment::Playing, StopsSetting::SMART, &[]);
        texts.extend(
            (view.objects.iter())
                .filter(|object| object.zone == ZoneName::Stack)
                .filter(|object| object.name.as_deref() == Some(URO_TITAN_OF_NATURES_WRATH))
                .map(|object| object.text.clone()),
        );
    })
    .unwrap();
    assert!(!texts.is_empty());
    texts
}

/// Both players can tell on the stack that Uro did not escape and will be sacrificed: the client
/// dims the line that the text leaves out. A Uro that escaped keeps its whole text.
#[test]
fn a_spell_that_did_not_escape_leaves_out_its_escape_line() {
    const HAND: Scenario = BASE
        .hand(P0, &[URO_TITAN_OF_NATURES_WRATH])
        .battlefield(P0, &[FOREST, ISLAND, ISLAND])
        .actions(&[ME.casts(URO_TITAN_OF_NATURES_WRATH), Action::Resolve]);
    const ESCAPES: Scenario = BASE
        .graveyard(
            P0,
            &[
                URO_TITAN_OF_NATURES_WRATH,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
                FOREST,
            ],
        )
        .battlefield(P0, &[FOREST, FOREST, ISLAND, ISLAND])
        .actions(&[
            Action::Cast {
                player: P0,
                card: URO_TITAN_OF_NATURES_WRATH,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            Action::Resolve,
        ]);
    for viewer in [P0, P1] {
        for text in uros_text_on_the_stack(&HAND, viewer) {
            let text = text.expect("the text is not the printed one");
            assert!(text.contains("sacrifice it unless it escaped"), "{text}");
            assert!(!text.contains("Escape\u{2014}"), "{text}");
        }
        assert!(
            (uros_text_on_the_stack(&ESCAPES, viewer)
                .into_iter()
                .flatten())
            .all(|text| text.contains("Escape\u{2014}"))
        );
    }
}
