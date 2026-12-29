//! The choice between exiling cards from a graveyard and paying more mana, on the casting path the
//! installed client uses.

use crate::play::{Play, card};
use vellum_cards::names::{ISLAND, MOUNTAIN, PLAINS, SOARING_STONEGLIDER, SWAMP};
use vellum_scenario::{P0, P1, Scenario};
use vellum_session::prompt::{ButtonId, Purpose};
use vellum_session::protocol::{Side, ZoneName};

/// A cast taken back while its caster picks the two cards to exile returns the game to what it was:
/// the spell is in hand, the whole graveyard is in place and no land is tapped.
#[test]
fn a_cast_taken_back_while_exiling_cards_keeps_the_graveyard() {
    let board = Scenario::new("a cast that exiles two cards")
        .battlefield(P0, &[PLAINS; 5])
        .hand(P0, &[SOARING_STONEGLIDER])
        .graveyard(P0, &[ISLAND, SWAMP, MOUNTAIN])
        .library(P0, &[PLAINS; 6])
        .library(P1, &[PLAINS; 6]);
    let mut play = Play::scenario(&board);
    let before = play.game.state().clone();
    let log = play.game.replay().log.clone();
    let spell = play.named(SOARING_STONEGLIDER, ZoneName::Hand, Side::YOU)[0];
    play.on(spell);
    let buttons: Vec<ButtonId> = (play.decision().prompt.buttons.iter())
        .map(|button| button.id)
        .collect();
    assert!(buttons.len() >= 2, "{}", play.prompt());
    play.press(buttons[0]);
    assert!(!play.decision().prompt.is(Purpose::CostChoice));
    let marks = &play.decision().prompt.marks;
    assert_eq!(marks.len(), 3, "{}", play.prompt());
    let island = play.named(ISLAND, ZoneName::Graveyard, Side::YOU)[0];
    assert!(marks.iter().any(|mark| mark.on == card(island)));
    play.on(island);
    play.view = play.game.cancel().unwrap();
    assert_eq!(*play.game.state(), before);
    assert_eq!(play.game.replay().log, log);
    assert_eq!(
        play.named(SOARING_STONEGLIDER, ZoneName::Hand, Side::YOU),
        [spell]
    );
}
