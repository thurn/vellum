//! The choice of a source of damage where one source has left its zone, as the card that Shieldmage
//! Advocate returned to its owner's hand has: the permanents are clicked on the table, and the card
//! that is gone has the prompt's one button.

use crate::play;

use play::Play;
use vellum_cards::names::{ISLAND, ORNITHOPTER, OUST, SHIELDMAGE_ADVOCATE};
use vellum_engine::TurnStep;
use vellum_engine::card::Purpose;
use vellum_scenario::{P0, P1, Scenario};
use vellum_session::prompt::{ButtonId, ShapeBody};
use vellum_session::protocol::{Candidate, Side, ZoneName};
use vellum_session::script::{Mark, Subject};

/// Plays to the Advocate's choice of a source, after it returned the opponent's Oust.
fn at_the_choice() -> Play {
    let mut play = Play::scenario(
        &Scenario::new("a source that left")
            .at(3, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[SHIELDMAGE_ADVOCATE])
            .battlefield(P1, &[ORNITHOPTER, ISLAND, ISLAND])
            .graveyard(P1, &[OUST])
            .library(P0, &[ISLAND; 6])
            .library(P1, &[ISLAND; 6]),
    );
    play.choose(|c| matches!(c, Candidate::Activate { .. }));
    while !play.decision().prompt.is(Purpose::Choose) {
        if play.decision().prompt.is(Purpose::Target) {
            play.choose(|c| matches!(c, Candidate::Object { .. } | Candidate::Player { .. }));
        } else {
            play.choose(|c| *c == Candidate::Pass);
        }
    }
    play
}

#[test]
fn a_permanent_is_clicked_where_it_lies() {
    let mut play = at_the_choice();
    let prompt = play.decision().prompt.clone();
    assert!(matches!(&prompt.body, ShapeBody::Pick { tray, .. } if tray.is_empty()));
    let [button] = &prompt.buttons[..] else {
        panic!("one button, for the card that left: {:?}", prompt.buttons);
    };
    assert!(matches!(button.id, ButtonId::Option { .. }));
    let ornithopter = play.named(ORNITHOPTER, ZoneName::Battlefield, Side::OPPONENT)[0];
    let marked = |on| (prompt.marks.iter()).any(|m| m.on == on && m.mark == Mark::Eligible);
    assert!(marked(Subject::Object { slot: ornithopter }));
    // Both of two identical lands can be clicked, though the engine offers one.
    for island in play.named(ISLAND, ZoneName::Battlefield, Side::OPPONENT) {
        assert!(marked(Subject::Object { slot: island }));
    }
    play.on(ornithopter);
    assert!(!play.decision().prompt.is(Purpose::Choose));
}

#[test]
fn the_card_that_left_is_chosen_by_its_button() {
    let mut play = at_the_choice();
    let button = play.decision().prompt.buttons[0].id;
    play.press(button);
    assert!(!play.decision().prompt.is(Purpose::Choose));
}
