//! The two cards that The Mimeoplasm exiles from graveyards as it enters, picked by clicks alone in
//! a browser with a tab for each graveyard, and the choice of which of them it copies.

use crate::play;

use play::Play;
use vellum_cards::names::{
    COLOSSAL_DREADMAW, FOREST, GRIZZLY_BEARS, HILL_GIANT, ISLAND, PLAINS, SWAMP, THE_MIMEOPLASM,
};
use vellum_engine::TurnStep;
use vellum_engine::card::Purpose;
use vellum_scenario::{P0, P1, Scenario};
use vellum_session::prompt::{ButtonId, ShapeBody};
use vellum_session::protocol::{Candidate, Side, ZoneName};

const TABLE: Scenario = Scenario::new("exiled pair")
    .at(3, P0, TurnStep::PrecombatMain)
    .hand(P0, &[THE_MIMEOPLASM])
    .battlefield(P0, &[SWAMP, FOREST, ISLAND, ISLAND, ISLAND])
    .graveyard(P0, &[GRIZZLY_BEARS])
    .graveyard(P1, &[COLOSSAL_DREADMAW, HILL_GIANT])
    .library(P0, &[PLAINS; 6])
    .library(P1, &[PLAINS; 6]);

/// Colossal Dreadmaw lies under Hill Giant, where its pile doesn't show it.
#[test]
fn a_card_buried_in_a_graveyard_can_be_one_of_the_pair() {
    let mut play = Play::scenario(&TABLE);
    play.choose(|c| matches!(c, Candidate::Cast { .. }));
    assert!(play.decision().prompt.is(Purpose::May), "{}", play.prompt());
    play.choose(|c| *c == Candidate::Yes);
    assert!(
        play.decision().prompt.is(Purpose::ExileCost),
        "{}",
        play.prompt()
    );
    let theirs = |name| play.named(name, ZoneName::Graveyard, Side::OPPONENT)[0];
    let (dreadmaw, giant) = (theirs(COLOSSAL_DREADMAW), theirs(HILL_GIANT));
    let bears = play.named(GRIZZLY_BEARS, ZoneName::Graveyard, Side::YOU)[0];
    let tray = |play: &Play| {
        let ShapeBody::Pick { tray, .. } = &play.decision().prompt.body else {
            panic!("not a pick: {}", play.prompt());
        };
        let mut cards = tray.clone();
        cards.sort_unstable();
        cards
    };
    let mut both = [dreadmaw, giant];
    both.sort_unstable();
    assert_eq!(tray(&play), both);
    play.on(dreadmaw);
    assert!(
        !play.prompt().contains("confirm[Submit 1]*"),
        "{}",
        play.prompt()
    );
    play.press(ButtonId::ShowZone {
        player: Side::YOU,
        zone: ZoneName::Graveyard,
    });
    assert_eq!(tray(&play), [bears]);
    play.on(bears);
    assert_eq!(play.press(ButtonId::Confirm), None);

    assert!(
        play.decision().prompt.is(Purpose::EnterAsCopy),
        "{}",
        play.prompt()
    );
    let exiled = play.named(COLOSSAL_DREADMAW, ZoneName::Exile, Side::OPPONENT)[0];
    play.on(exiled);
    if play.decision().prompt.is(Purpose::EnterAsCopy) {
        assert_eq!(play.press(ButtonId::Confirm), None);
    }
    assert_eq!(
        play.named(COLOSSAL_DREADMAW, ZoneName::Battlefield, Side::YOU)
            .len(),
        1
    );
}
