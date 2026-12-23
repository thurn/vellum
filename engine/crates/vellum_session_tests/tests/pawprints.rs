//! The chooser of a spell whose modes are chosen within a budget of pawprints, as Season of
//! Loss's "Choose up to five {P} worth of modes", answered by clicks alone.

use vellum_cards::names::{GRIZZLY_BEARS, ISLAND, SEASON_OF_LOSS, SWAMP};
use vellum_engine::card::Purpose;
use vellum_scenario::{P0, P1, Scenario};
use vellum_session::prompt::{ButtonId, ModeSelection, ShapeBody};
use vellum_session::protocol::{Side, ZoneName};

use crate::play::Play;

fn offered() -> Play {
    let mut play = Play::scenario(
        &Scenario::new("Season of Loss offers its modes")
            .battlefield(P0, &[SWAMP; 5])
            .battlefield(P1, &[GRIZZLY_BEARS; 2])
            .hand(P0, &[SEASON_OF_LOSS])
            .library(P0, &[ISLAND; 6])
            .library(P1, &[ISLAND; 6]),
    );
    let card = play.named(SEASON_OF_LOSS, ZoneName::Hand, Side::YOU)[0];
    play.on(card);
    play
}

fn bears_left(play: &Play) -> usize {
    play.named(GRIZZLY_BEARS, ZoneName::Battlefield, Side::OPPONENT)
        .len()
}

fn selection(play: &Play) -> ModeSelection {
    match &play.decision().prompt.body {
        ShapeBody::Mode {
            selection: Some(selection),
            ..
        } => selection.clone(),
        _ => panic!("the modes should be open: {}", play.prompt()),
    }
}

/// The chooser holds each pick while the budget lasts and takes one back, and Done casts the
/// spell with all of them.
#[test]
fn a_chooser_with_a_budget_holds_repeated_picks_until_done() {
    let mut play = offered();
    let prompt = &play.decision().prompt;
    assert_eq!(crate::common::english(&prompt.title), "Choose Modes");
    assert_eq!(
        crate::common::english(&prompt.subtitle),
        "You may choose the same option more than once."
    );
    let open = selection(&play);
    assert_eq!(open.budget, Some(5));
    let weights: Vec<_> = open.options.iter().map(|o| o.pawprints).collect();
    assert_eq!(weights, [Some(1), Some(2), Some(3)]);
    let modes: Vec<u16> = (open.options.iter())
        .map(|o| o.candidate.expect("every mode is legal"))
        .collect();

    let mut picked_after = |button| {
        play.press(button);
        let now = selection(&play);
        (now.picked.clone(), now.pawprints_left())
    };
    let pick = |mode: usize| ButtonId::Option { index: modes[mode] };
    let unpick = |mode: usize| ButtonId::Unpick { index: modes[mode] };
    assert_eq!(picked_after(pick(2)), (vec![0, 0, 1], Some(2)));
    // Three more pawprints do not fit.
    assert_eq!(picked_after(pick(2)), (vec![0, 0, 1], Some(2)));
    assert_eq!(picked_after(pick(0)), (vec![1, 0, 1], Some(1)));
    assert_eq!(picked_after(unpick(2)), (vec![1, 0, 0], Some(4)));
    assert_eq!(picked_after(unpick(2)), (vec![1, 0, 0], Some(4)));
    assert_eq!(picked_after(pick(0)), (vec![2, 0, 0], Some(3)));

    play.press(ButtonId::Confirm);
    assert!(!play.decision().prompt.is(Purpose::Modes));
    assert_eq!(bears_left(&play), 0, "each of two picks took a creature");
}

/// Done with no mode picked casts the spell, and with the budget spent asks nothing more.
#[test]
fn a_chooser_with_a_budget_answers_with_no_mode_and_with_all_of_it() {
    for picks in [0, 5] {
        let mut play = offered();
        let index = selection(&play).options[0].candidate.expect("a legal mode");
        for _ in 0..picks {
            play.press(ButtonId::Option { index });
        }
        play.press(ButtonId::Confirm);
        assert!(!play.decision().prompt.is(Purpose::Modes));
        let cast = play.named(SEASON_OF_LOSS, ZoneName::Graveyard, Side::YOU);
        assert_eq!(cast.len(), 1, "{picks} picks cast the spell");
        assert_eq!(bears_left(&play), if picks == 0 { 2 } else { 0 });
    }
}
