//! The pick of an exiled card that an opponent owns, which Processor Assault's cost puts into that
//! player's graveyard, answered by clicks alone in a tray of those cards.

use crate::play;

use play::Play;
use vellum_cards::names::{
    COUNTERSPELL, GRIZZLY_BEARS, HILL_GIANT, MOUNTAIN, PLAINS, PROCESSOR_ASSAULT,
};
use vellum_engine::TurnStep;
use vellum_engine::card::Purpose;
use vellum_scenario::{P0, P1, Scenario};
use vellum_session::prompt::{ButtonId, ShapeBody};
use vellum_session::protocol::{Candidate, ObjectId, Side, ZoneName};

/// The opponent owns two cards in exile, and the player one, which can't pay.
const TABLE: Scenario = Scenario::new("process")
    .at(3, P0, TurnStep::PrecombatMain)
    .hand(P0, &[PROCESSOR_ASSAULT])
    .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
    .battlefield(P1, &[HILL_GIANT])
    .exile(P0, &[PLAINS])
    .exile(P1, &[GRIZZLY_BEARS, COUNTERSPELL])
    .library(P0, &[PLAINS; 6])
    .library(P1, &[PLAINS; 6]);

fn exiled(play: &Play, name: &str) -> ObjectId {
    play.named(name, ZoneName::Exile, Side::OPPONENT)[0]
}

/// Casts the spell at the one creature and stands at the choice of the card that pays.
fn cast() -> Play {
    let mut play = Play::scenario(&TABLE);
    play.choose(|c| matches!(c, Candidate::Cast { .. }));
    if play.decision().prompt.is(Purpose::Target) {
        let giant = play.named(HILL_GIANT, ZoneName::Battlefield, Side::OPPONENT)[0];
        play.on(giant);
    }
    assert!(
        play.decision().prompt.is(Purpose::Process),
        "{}",
        play.prompt()
    );
    play
}

#[test]
fn the_tray_holds_the_cards_opponents_own_in_exile() {
    let play = cast();
    let prompt = &play.decision().prompt;
    assert_eq!(
        crate::common::english(&prompt.title),
        "Put a card an opponent owns from exile into that player’s graveyard."
    );
    let ShapeBody::Pick { tray, .. } = &prompt.body else {
        panic!("not a pick: {:?}", prompt.body);
    };
    let mut shown = tray.clone();
    shown.sort_unstable();
    let mut theirs = [exiled(&play, GRIZZLY_BEARS), exiled(&play, COUNTERSPELL)];
    theirs.sort_unstable();
    assert_eq!(shown, theirs);
}

/// Nothing is paid until the button is pressed: a pick can be taken back or changed first.
#[test]
fn a_pick_waits_for_submit_and_can_be_taken_back() {
    let mut play = cast();
    let (bears, counterspell) = (exiled(&play, GRIZZLY_BEARS), exiled(&play, COUNTERSPELL));
    let ready = |play: &Play| play.prompt().contains("confirm[Submit 1]*");
    assert!(!ready(&play), "{}", play.prompt());
    play.on(bears);
    assert!(ready(&play), "{}", play.prompt());
    play.on(bears);
    assert!(!ready(&play), "{}", play.prompt());
    play.on(counterspell);
    assert!(ready(&play), "{}", play.prompt());
    assert_eq!(play.press(ButtonId::Confirm), None);
    let graveyard = |play: &Play, name| play.named(name, ZoneName::Graveyard, Side::OPPONENT).len();
    assert_eq!(graveyard(&play, COUNTERSPELL), 1);
    assert_eq!(graveyard(&play, GRIZZLY_BEARS), 0);
    exiled(&play, GRIZZLY_BEARS);
}

#[test]
fn cancel_takes_back_the_cast_and_leaves_the_cards_in_exile() {
    let mut play = cast();
    let bears = exiled(&play, GRIZZLY_BEARS);
    play.on(bears);
    play.view = play.game.cancel().unwrap();
    assert!(play.decision().prompt.is(Purpose::Priority));
    exiled(&play, GRIZZLY_BEARS);
    exiled(&play, COUNTERSPELL);
    assert_eq!(
        play.named(PROCESSOR_ASSAULT, ZoneName::Hand, Side::YOU)
            .len(),
        1
    );
}
