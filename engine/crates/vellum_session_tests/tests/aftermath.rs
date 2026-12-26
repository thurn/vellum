//! Casting the first half of an aftermath card from hand.

use crate::play::Play;
use vellum_cards::names::{CUT_RIBBONS, GRIZZLY_BEARS, MOUNTAIN};
use vellum_engine::TurnStep;
use vellum_scenario::{P0, P1, Scenario};
use vellum_session::prompt::ButtonId;
use vellum_session::protocol::{Candidate, Side, ZoneName};

const HAND: Scenario = Scenario::new("aftermath in hand")
    .at(3, P0, TurnStep::PrecombatMain)
    .hand(P0, &[CUT_RIBBONS])
    .battlefield(P0, &[MOUNTAIN; 2])
    .battlefield(P1, &[GRIZZLY_BEARS])
    .library(P0, &[MOUNTAIN; 6])
    .library(P1, &[MOUNTAIN; 6]);

#[test]
fn the_aftermath_half_is_visible_but_unavailable_in_hand() {
    let mut play = Play::scenario(&HAND);
    let card = play.named("Cut", ZoneName::Hand, Side::YOU)[0];
    let priority = play.prompt();
    let ways = play.on(card).expect("Choose One opens before casting Cut");
    assert!(ways.starts_with("mode act: Choose One"), "{ways}");
    assert!(ways.contains("[Cast Cut] face1(Cast Ribbons)"), "{ways}");
    assert_eq!(play.press(ButtonId::Face { face: 1 }), Some(ways));
    assert_eq!(play.press(ButtonId::Decline), Some(priority));

    play.on(card);
    let index = play
        .decision()
        .candidates
        .iter()
        .position(|c| matches!(c.option, Candidate::Cast { face: 0, .. }))
        .and_then(|index| u16::try_from(index).ok())
        .expect("Cut is available");
    assert_eq!(play.press(ButtonId::Option { index }), None);
    let mut direct = Play::scenario(&HAND);
    direct.choose(|c| matches!(c, Candidate::Cast { face: 0, .. }));
    assert_eq!(play.game.replay().log, direct.game.replay().log);
}
