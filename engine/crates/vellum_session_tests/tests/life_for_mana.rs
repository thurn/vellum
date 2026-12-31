//! Life that Channel, Yavimaya Bloomsage's prepare spell, lets the human pay for mana, as their
//! screen shows it: their life total glows at their priority and takes a click, and a "Pay 1 life"
//! button stands beside the lands that pay a cost, which starts unused and is taken back with the
//! cast it was pressed in.

use vellum_cards::names::{
    FOREST, MANALITH, SKYCOACH_WAYPOINT, YAVIMAYA_BLOOMSAGE_CHANNEL as BLOOMSAGE,
};
use vellum_engine::TurnStep;
use vellum_engine::card::Purpose;
use vellum_scenario::{P0, P1, Scenario};
use vellum_session::StopsSetting;
use vellum_session::prompt::{ButtonId, Click, ShapeBody};
use vellum_session::protocol::{Candidate, Side, ZoneName};
use vellum_session::script::{Mark, Subject};

use crate::common::english;
use crate::play::Play;

const CHANNEL: Scenario = Scenario::new("Channel")
    .at(3, P0, TurnStep::PrecombatMain)
    .hand(P0, &[MANALITH])
    .library(P0, &[FOREST; 6])
    .library(P1, &[FOREST; 6]);

/// Channel's five lands with Waypoint, and three more for Manalith.
const EIGHT: &[&str] = &[
    BLOOMSAGE,
    SKYCOACH_WAYPOINT,
    FOREST,
    FOREST,
    FOREST,
    FOREST,
    FOREST,
    FOREST,
    FOREST,
    FOREST,
];

/// The human prepares Bloomsage and resolves Channel, with `lands` untapped after it.
fn channeled(lands: &'static [&'static str], auto_tap: bool) -> Play {
    let stops = StopsSetting {
        auto_tap,
        ..StopsSetting::SMART
    };
    let mut play = Play::with(&CHANNEL.battlefield(P0, lands), None, stops);
    assert!(!life_glows(&play));
    let waypoint = play.named(SKYCOACH_WAYPOINT, ZoneName::Battlefield, Side::YOU)[0];
    play.choose(|c| matches!(c, Candidate::Activate { slot, .. } if *slot == waypoint));
    settle(&mut play);
    let manalith = play.named(MANALITH, ZoneName::Hand, Side::YOU)[0];
    play.choose(|c| matches!(c, Candidate::Cast { slot, .. } if *slot != manalith));
    settle(&mut play);
    play
}

/// Takes the first answer to each question until the human has priority with nothing on the stack.
fn settle(play: &mut Play) {
    while !play.decision().prompt.is(Purpose::Priority) || !play.view.stack.is_empty() {
        play.choose(|_| true);
    }
}

/// The button that pays life, if the prompt has it.
fn life_button(play: &Play) -> Option<ButtonId> {
    (play.decision().prompt.buttons.iter())
        .find(|b| english(&b.label) == "Pay 1 life")
        .map(|b| b.id)
}

const LIFE_TOTAL: Subject = Subject::Player { player: Side::YOU };

/// Whether the player's own life total glows, as something a click pays with.
fn life_glows(play: &Play) -> bool {
    (play.decision().prompt.marks.iter()).any(|m| m.on == LIFE_TOTAL && m.mark == Mark::Eligible)
}

fn life(play: &Play) -> i64 {
    play.view.players.you().life
}

#[test]
fn a_click_on_the_life_total_pays_life_at_priority_as_often_as_it_is_made() {
    let mut play = channeled(EIGHT, true);
    for left in [19, 18, 17] {
        assert!(life_glows(&play));
        assert_eq!(life_button(&play), None);
        let click = Click::On { on: LIFE_TOTAL };
        assert_eq!(play.click(click), None, "the click answers the priority");
        assert!(play.decision().prompt.is(Purpose::Priority));
        assert_eq!(life(&play), left);
    }
    let card = play.named(MANALITH, ZoneName::Hand, Side::YOU)[0];
    play.choose(|c| matches!(c, Candidate::Cast { slot, .. } if *slot == card));
    settle(&mut play);
    assert_eq!(
        play.named(MANALITH, ZoneName::Battlefield, Side::YOU).len(),
        1
    );
    assert_eq!(life(&play), 17, "the mana that life made paid for it");
}

/// Beside lands that pay the whole cost the button is there unused, each press pays for part of the
/// cost, and cancelling the cast gives the life back.
#[test]
fn a_button_beside_the_lands_pays_part_of_a_cost_and_is_taken_back_with_the_cast() {
    let mut play = channeled(EIGHT, false);
    let cast = |play: &mut Play| {
        let card = play.named(MANALITH, ZoneName::Hand, Side::YOU)[0];
        play.choose(|c| matches!(c, Candidate::Cast { slot, .. } if *slot == card));
        assert!(play.decision().prompt.is(Purpose::Mana));
        assert!(matches!(play.decision().prompt.body, ShapeBody::Pay { .. }));
        assert_eq!(life(play), 20, "nothing is paid yet");
    };
    cast(&mut play);
    let button = life_button(&play).expect("the button is beside the lands");
    assert_eq!(play.press(button), None);
    assert_eq!(life(&play), 19);
    assert!(life_button(&play).is_some());
    assert!(play.decision().cancellable);
    play.view = play.game.cancel().unwrap();
    assert_eq!(life(&play), 20);
    assert_eq!(play.named(MANALITH, ZoneName::Hand, Side::YOU).len(), 1);

    cast(&mut play);
    let button = life_button(&play).unwrap();
    play.press(button);
    assert_eq!(play.press(ButtonId::Auto), None, "the lands pay the rest");
    settle(&mut play);
    assert_eq!(life(&play), 19);
    assert_eq!(
        play.named(MANALITH, ZoneName::Battlefield, Side::YOU).len(),
        1
    );
}
