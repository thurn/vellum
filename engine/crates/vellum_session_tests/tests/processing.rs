//! The pick of an exiled card that an opponent owns, which Processor Assault's cost puts into that
//! player's graveyard, and the yes or no and the picks of two cards as Ulamog's Despoiler enters,
//! answered by clicks alone in a tray of those cards.

use crate::play;

use play::Play;
use vellum_cards::names::{
    COUNTERSPELL, GRIZZLY_BEARS, HILL_GIANT, INDUCED_AMNESIA, ISLAND, MOUNTAIN, PLAINS,
    PROCESSOR_ASSAULT, STOCK_UP, ULAMOGS_DESPOILER,
};
use vellum_engine::TurnStep;
use vellum_engine::card::Purpose;
use vellum_scenario::{P0, P1, P2, Scenario};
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
    assault(&mut play);
    play
}

/// [`cast`] in a game already begun.
fn assault(play: &mut Play) {
    let spell = play.named(PROCESSOR_ASSAULT, ZoneName::Hand, Side::YOU)[0];
    play.choose(|c| matches!(c, Candidate::Cast { slot, .. } if *slot == spell));
    if play.decision().prompt.is(Purpose::Target) {
        let giant = play.named(HILL_GIANT, ZoneName::Battlefield, Side::OPPONENT)[0];
        play.on(giant);
    }
    assert!(
        play.decision().prompt.is(Purpose::Process),
        "{}",
        play.prompt()
    );
}

#[test]
fn the_tray_holds_the_cards_opponents_own_in_exile() {
    let play = cast();
    let prompt = &play.decision().prompt;
    assert_eq!(
        crate::common::english(&prompt.subtitle),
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

/// Nothing happens at the button before a card is picked: the cost can't be paid with none.
#[test]
fn an_empty_pick_is_not_submitted() {
    let mut play = cast();
    let before = play.prompt();
    assert_eq!(play.press(ButtonId::Confirm), Some(before));
    assert!(play.decision().prompt.is(Purpose::Process));
    exiled(&play, GRIZZLY_BEARS);
    exiled(&play, COUNTERSPELL);
}

/// Two cards that the player exiled face down from the opponent's hand, and one face up.
const PILE: Scenario = Scenario::new("process a pile")
    .at(3, P0, TurnStep::PrecombatMain)
    .hand(P0, &[INDUCED_AMNESIA, PROCESSOR_ASSAULT])
    .battlefield(P0, &[ISLAND, ISLAND, ISLAND, MOUNTAIN, MOUNTAIN])
    .hand(P1, &[GRIZZLY_BEARS, STOCK_UP])
    .battlefield(P1, &[HILL_GIANT])
    .exile(P1, &[COUNTERSPELL])
    .library(P0, &[PLAINS; 6])
    .library(P1, &[PLAINS; 6]);

/// A face-down pile is one card back in the tray, and it stays unknown when the cast is taken
/// back. Once the cost is paid, a card of the pile is face up in the graveyard.
#[test]
fn a_concealed_pile_is_one_card_back_until_the_cost_is_paid() {
    let mut play = Play::scenario(&PILE);
    let amnesia = play.named(INDUCED_AMNESIA, ZoneName::Hand, Side::YOU)[0];
    play.choose(|c| matches!(c, Candidate::Cast { slot, .. } if *slot == amnesia));
    if play.decision().prompt.is(Purpose::Target) {
        play.choose(|c| {
            *c == Candidate::Player {
                player: Side::OPPONENT,
            }
        });
    }
    let back = |play: &Play| {
        let ShapeBody::Pick { tray, .. } = &play.decision().prompt.body else {
            panic!("{}", play.prompt());
        };
        assert_eq!(tray.len(), 2, "{}", play.prompt());
        let backs: Vec<_> = (tray.iter().copied())
            .filter(|&slot| play.object(slot).name.is_none())
            .collect();
        assert_eq!(backs.len(), 1, "{}", play.prompt());
        backs[0]
    };
    assault(&mut play);
    let pile = back(&play);
    play.on(pile);
    play.view = play.game.cancel().unwrap();
    let known = |play: &Play, zone| {
        (play.view.objects.iter())
            .filter(|o| o.zone == zone && o.owner == Side::OPPONENT)
            .filter(|o| matches!(o.name.as_deref(), Some(GRIZZLY_BEARS | STOCK_UP)))
            .count()
    };
    assert_eq!(known(&play, ZoneName::Exile), 0);
    assault(&mut play);
    let pile = back(&play);
    play.on(pile);
    assert_eq!(play.press(ButtonId::Confirm), None);
    assert_eq!(known(&play, ZoneName::Graveyard), 1);
    assert_eq!(known(&play, ZoneName::Exile), 0);
    exiled(&play, COUNTERSPELL);
}

/// With cards of two opponents to pick from, each opponent's stand under a label.
#[test]
fn cards_of_two_opponents_say_whose_they_are() {
    const OWNERS: Scenario = Scenario::new("process of two owners")
        .seats(3)
        .at(3, P0, TurnStep::PrecombatMain)
        .hand(P0, &[PROCESSOR_ASSAULT])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[HILL_GIANT])
        .exile(P1, &[GRIZZLY_BEARS, COUNTERSPELL])
        .exile(P2, &[STOCK_UP])
        .library(P0, &[PLAINS; 6])
        .library(P1, &[PLAINS; 6])
        .library(P2, &[PLAINS; 6]);
    let mut play = Play::large(&OWNERS);
    assault(&mut play);
    let groups: Vec<_> = (play.decision().prompt.tray_groups.iter())
        .map(|group| (crate::common::english(&group.label), group.cards.len()))
        .collect();
    assert_eq!(
        groups,
        [
            ("Opponent's Exile".to_owned(), 2),
            ("Opponent 2's Exile".to_owned(), 1),
        ]
    );
    // One opponent's cards need no label.
    assert!(cast().decision().prompt.tray_groups.is_empty());
}

/// The opponent owns one card in exile more than Ulamog's Despoiler takes.
const ENTRY: Scenario = Scenario::new("process as it enters")
    .at(3, P0, TurnStep::PrecombatMain)
    .hand(P0, &[ULAMOGS_DESPOILER])
    .battlefield(P0, &[MOUNTAIN; 6])
    .exile(P1, &[GRIZZLY_BEARS, COUNTERSPELL, STOCK_UP])
    .library(P0, &[PLAINS; 6])
    .library(P1, &[PLAINS; 6]);

/// Casts the Despoiler and stands at the question before any card is picked.
fn entering() -> Play {
    let mut play = Play::scenario(&ENTRY);
    play.choose(|c| matches!(c, Candidate::Cast { .. }));
    assert!(play.decision().prompt.is(Purpose::May), "{}", play.prompt());
    play
}

#[test]
fn a_permanent_that_enters_asks_first_and_then_for_exactly_two_cards() {
    let mut play = entering();
    assert!(play.prompt().contains("Take Action"), "{}", play.prompt());
    assert!(play.prompt().contains("Decline"), "{}", play.prompt());
    play.choose(|c| *c == Candidate::Yes);
    assert_eq!(
        crate::common::english(&play.decision().prompt.subtitle),
        "Put two cards your opponents own from exile into their owners’ graveyards."
    );
    let (bears, counterspell) = (exiled(&play, GRIZZLY_BEARS), exiled(&play, COUNTERSPELL));
    let ready = |play: &Play| play.prompt().contains("confirm[Submit 2]*");
    play.on(bears);
    assert!(!ready(&play), "{}", play.prompt());
    play.on(counterspell);
    assert!(ready(&play), "{}", play.prompt());
    assert_eq!(play.press(ButtonId::Confirm), None);
    let graveyard = |name| play.named(name, ZoneName::Graveyard, Side::OPPONENT).len();
    assert_eq!((graveyard(GRIZZLY_BEARS), graveyard(COUNTERSPELL)), (1, 1));
    exiled(&play, STOCK_UP);
}

/// The yes can be taken back until the cards move, and then declined.
#[test]
fn a_yes_can_be_taken_back_and_declined() {
    let mut play = entering();
    play.choose(|c| *c == Candidate::Yes);
    play.view = play.game.undo().unwrap();
    assert!(play.decision().prompt.is(Purpose::May));
    play.choose(|c| *c == Candidate::No);
    for card in [GRIZZLY_BEARS, COUNTERSPELL, STOCK_UP] {
        exiled(&play, card);
    }
    assert_eq!(
        play.named(ULAMOGS_DESPOILER, ZoneName::Battlefield, Side::YOU)
            .len(),
        1
    );
}
