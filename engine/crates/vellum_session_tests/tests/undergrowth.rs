//! The count that a card with an undergrowth ability shows before it is cast and on the stack.

use vellum_cards::names::{
    BRAINSTORM, FOREST, GRIZZLY_BEARS, HILL_GIANT, KRAUL_HARPOONER, ORNITHOPTER,
};
use vellum_engine::{Observation, Seat, TurnStep};
use vellum_scenario::prelude::ME;
use vellum_scenario::{Action, P0, P1, Scenario};
use vellum_session::StopsSetting;
use vellum_session::protocol::{Moment, ZoneName, player_view};

const BASE: Scenario = Scenario::new("undergrowth")
    .at(3, P0, TurnStep::PrecombatMain)
    .hand(P0, &[KRAUL_HARPOONER, GRIZZLY_BEARS])
    .battlefield(P0, &[FOREST, FOREST])
    .graveyard(P1, &[HILL_GIANT, HILL_GIANT, HILL_GIANT])
    .library(P0, &[FOREST; 6])
    .library(P1, &[FOREST; 6]);

/// The counts that `viewer` sees, with the name of each card that shows one.
fn seen(scenario: &Scenario, viewer: Seat) -> Vec<(String, u32)> {
    let (table, mut state) = vellum_scenario::position(&vellum_cards::CARDS, scenario).unwrap();
    vellum_engine::rederive(&mut state, &table).unwrap();
    let observed = Observation::new(&state, viewer);
    let view = player_view(&table, observed, Moment::Playing, StopsSetting::SMART, &[]);
    (view.objects.iter())
        .filter_map(|object| Some((object.name.clone()?, object.undergrowth?)))
        .collect()
}

/// An artifact creature counts, a sorcery and the other player's creatures do not, and an empty
/// graveyard shows 0. Only the player holding the card sees its count.
#[test]
fn a_card_in_hand_counts_the_creature_cards_in_its_owners_graveyard() {
    let count = |n| vec![(KRAUL_HARPOONER.to_owned(), n)];
    let two = BASE.graveyard(P0, &[HILL_GIANT, ORNITHOPTER, BRAINSTORM]);
    assert_eq!(seen(&two, P0), count(2));
    assert_eq!(seen(&two, P1), []);
    assert_eq!(seen(&BASE, P0), count(0));
}

/// A spell is public and so is a graveyard, so both players see the count on the stack. Once it
/// is a permanent, it shows none.
#[test]
fn both_players_see_the_count_of_a_spell_and_none_of_a_permanent() {
    const CAST: Scenario = BASE
        .graveyard(P0, &[HILL_GIANT, ORNITHOPTER])
        .actions(&[ME.casts(KRAUL_HARPOONER), Action::Resolve]);
    let mut seen = Vec::new();
    vellum_scenario::visit(&vellum_cards::CARDS, &CAST, |table, state, _| {
        for viewer in [P0, P1] {
            let observed = Observation::new(state, viewer);
            let view = player_view(table, observed, Moment::Playing, StopsSetting::SMART, &[]);
            seen.extend(
                (view.objects.iter())
                    .filter(|object| object.name.as_deref() == Some(KRAUL_HARPOONER))
                    .map(|object| (viewer, object.zone, object.undergrowth)),
            );
        }
    })
    .unwrap();
    for viewer in [P0, P1] {
        let counts = |at| {
            (seen.iter())
                .filter(|&&(by, zone, _)| (by, zone) == (viewer, at))
                .map(|&(_, _, count)| count)
                .collect::<Vec<_>>()
        };
        assert!(counts(ZoneName::Stack).contains(&Some(2)), "{viewer:?}");
        assert!(!counts(ZoneName::Stack).contains(&None), "{viewer:?}");
    }
    let entered = BASE.battlefield(P0, &[KRAUL_HARPOONER]);
    assert_eq!(self::seen(&entered, P1), []);
}
