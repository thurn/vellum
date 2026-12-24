//! The question of forage, answered by clicks alone: one line over the table that a Food or the
//! graveyard answers, whichever decisions the engine asks it in.

use vellum_cards::names::{
    BUSHY_BODYGUARD, CAMELLIA_THE_SEEDMISER, CANDY_TRAIL, FEED_THE_CYCLE, FOREST, GOLDEN_EGG,
    GRIZZLY_BEARS, HILL_GIANT, ISLAND, PLAINS, SWAMP, THORNVAULT_FORAGER,
};
use vellum_engine::TurnStep;
use vellum_engine::card::Purpose;
use vellum_scenario::{P0, P1, Scenario};
use vellum_session::prompt::{ButtonId, PromptView, ShapeBody};
use vellum_session::protocol::{Candidate, ObjectId, Side, ZoneName};
use vellum_session::script::{Mark, Subject};

use crate::common::english;
use crate::play::Play;

const EFFECT: &str = "Forage a Food you control or three cards from your graveyard?";
const COST: &str = "Forage: Exile three cards from your graveyard or sacrifice a Food.";
const GRAVEYARD: ButtonId = ButtonId::ShowZone {
    player: Side::YOU,
    zone: ZoneName::Graveyard,
};

const BASE: Scenario = Scenario::new("forage")
    .at(3, P0, TurnStep::PrecombatMain)
    .library(P0, &[ISLAND; 6])
    .library(P1, &[ISLAND; 6]);

/// The prompt's buttons that the bar draws and the graveyard's, with those disabled in
/// parentheses and the one put forward starred.
fn buttons(play: &Play) -> Vec<String> {
    (play.decision().prompt.buttons.iter())
        .map(|b| {
            let words = english(&b.label);
            match (b.enabled, b.primary) {
                (false, _) => format!("({words})"),
                (true, true) => format!("{words}*"),
                (true, false) => words,
            }
        })
        .collect()
}

fn marked(prompt: &PromptView, mark: Mark) -> Vec<ObjectId> {
    let mut slots: Vec<_> = (prompt.marks.iter())
        .filter(|m| m.mark == mark)
        .filter_map(|m| match m.on {
            Subject::Object { slot } => Some(slot),
            _ => None,
        })
        .collect();
    slots.sort_unstable();
    slots
}

fn title(play: &Play) -> String {
    english(&play.decision().prompt.title)
}

fn yours(play: &Play, name: &str, zone: ZoneName) -> Vec<ObjectId> {
    play.named(name, zone, Side::YOU)
}

/// Bushy Bodyguard's trigger resolving with `foods` and `graveyard`.
fn effect(foods: &'static [&'static str], graveyard: &'static [&'static str]) -> Play {
    let mut play = Play::scenario(
        &BASE
            .hand(P0, &[BUSHY_BODYGUARD])
            .battlefield(P0, &[FOREST, FOREST])
            .permanents_named(foods)
            .graveyard(P0, graveyard),
    );
    let bodyguard = yours(&play, BUSHY_BODYGUARD, ZoneName::Hand)[0];
    play.on(bodyguard);
    for _ in 0..4 {
        if play.decision().prompt.is(Purpose::Forage)
            || !play.decision().prompt.is(Purpose::Priority)
        {
            break;
        }
        play.choose(|c| *c == Candidate::Pass);
    }
    play
}

trait Foods {
    fn permanents_named(self, foods: &'static [&'static str]) -> Self;
}

impl Foods for Scenario {
    fn permanents_named(self, foods: &'static [&'static str]) -> Self {
        match foods {
            [] => self,
            [GOLDEN_EGG] => self.battlefield(P0, &[FOREST, FOREST, GOLDEN_EGG]),
            _ => self.battlefield(P0, &[FOREST, FOREST, GOLDEN_EGG, CANDY_TRAIL]),
        }
    }
}

const FOUR: &[&str] = &[PLAINS, GRIZZLY_BEARS, HILL_GIANT, PLAINS];

/// A click on a Food picks it, one on another moves the pick, and one again takes it back.
#[test]
fn a_food_answers_an_effect_that_offers_to_forage() {
    let mut play = effect(&[GOLDEN_EGG, CANDY_TRAIL], FOUR);
    let egg = yours(&play, GOLDEN_EGG, ZoneName::Battlefield)[0];
    let trail = yours(&play, CANDY_TRAIL, ZoneName::Battlefield)[0];
    let mut foods = vec![egg, trail];
    foods.sort_unstable();
    assert_eq!(title(&play), EFFECT);
    assert_eq!(marked(&play.decision().prompt, Mark::Eligible), foods);
    let open = ["Decline", "(Submit 0)", "Your Graveyard"];
    assert_eq!(buttons(&play), open);
    play.on(egg);
    assert_eq!(
        buttons(&play),
        ["Decline", "Submit Food*", "Your Graveyard"]
    );
    play.on(egg);
    assert_eq!(buttons(&play), open);
    play.on(egg);
    play.on(trail);
    assert_eq!(marked(&play.decision().prompt, Mark::Selected), [trail]);
    assert_eq!(marked(&play.decision().prompt, Mark::Eligible), [egg]);
    play.press(ButtonId::Confirm);
    assert!(play.decision().prompt.is(Purpose::Priority));
    assert_eq!(yours(&play, CANDY_TRAIL, ZoneName::Graveyard).len(), 1);
    assert_eq!(yours(&play, GOLDEN_EGG, ZoneName::Battlefield).len(), 1);
    assert_eq!(play.view.players.you().graveyard.len(), 5);
}

/// The graveyard opens its cards, Cancel goes back to the line with nothing picked, and three
/// cards are exiled, the one left being the one not picked.
#[test]
fn three_cards_of_the_graveyard_answer_an_effect_that_offers_to_forage() {
    let mut play = effect(&[GOLDEN_EGG], FOUR);
    let bears = yours(&play, GRIZZLY_BEARS, ZoneName::Graveyard)[0];
    let giant = yours(&play, HILL_GIANT, ZoneName::Graveyard)[0];
    let plains = yours(&play, PLAINS, ZoneName::Graveyard);
    let line = play.prompt();
    play.on(yours(&play, GOLDEN_EGG, ZoneName::Battlefield)[0]);
    play.press(GRAVEYARD);
    let prompt = &play.decision().prompt;
    assert_eq!(english(&prompt.title), "Choose 3");
    assert_eq!(
        english(&prompt.subtitle),
        "Exile three cards or sacrifice a Food"
    );
    assert!(matches!(&prompt.body, ShapeBody::Pick { tray, .. } if tray.len() == 4));
    assert_eq!(buttons(&play), ["(Submit 0)", "Cancel"]);
    play.on(giant);
    play.on(bears);
    play.on(bears);
    assert_eq!(buttons(&play), ["(Submit 1)", "Cancel"]);
    play.press(ButtonId::Decline);
    assert_eq!(play.prompt(), line, "Cancel keeps no pick");
    play.press(GRAVEYARD);
    for slot in [plains[1], giant, plains[0]] {
        play.on(slot);
    }
    assert_eq!(buttons(&play), ["Submit 3*", "Cancel"]);
    // A fourth card is not picked.
    play.on(bears);
    assert_eq!(buttons(&play), ["Submit 3*", "Cancel"]);
    play.press(ButtonId::Confirm);
    assert!(play.decision().prompt.is(Purpose::Priority));
    assert_eq!(play.view.players.you().graveyard, [bears]);
    assert_eq!(yours(&play, GOLDEN_EGG, ZoneName::Battlefield).len(), 1);
}

/// Only the way that can be paid is offered, and Decline forages with nothing.
#[test]
fn a_way_that_cannot_be_paid_is_not_offered() {
    let mut play = effect(&[GOLDEN_EGG], &[PLAINS, PLAINS]);
    assert_eq!(buttons(&play), ["Decline", "(Submit 0)"]);
    play.press(ButtonId::Decline);
    assert!(play.decision().prompt.is(Purpose::Priority));
    assert_eq!(yours(&play, GOLDEN_EGG, ZoneName::Battlefield).len(), 1);

    let play = effect(&[], &[PLAINS, PLAINS, PLAINS]);
    assert_eq!(title(&play), EFFECT);
    assert_eq!(marked(&play.decision().prompt, Mark::Eligible), []);
    assert_eq!(buttons(&play), ["Decline", "(Submit 0)", "Your Graveyard"]);
}

/// Camellia's ability asks the question of a cost, over Cancel, and either way pays it with no
/// further question.
#[test]
fn a_cost_of_forage_is_one_prompt() {
    for by_food in [true, false] {
        let mut play = Play::scenario(
            &BASE
                .battlefield(P0, &[CAMELLIA_THE_SEEDMISER, SWAMP, SWAMP, GOLDEN_EGG])
                .graveyard(P0, FOUR),
        );
        play.on(yours(&play, CAMELLIA_THE_SEEDMISER, ZoneName::Battlefield)[0]);
        asks(&play, Purpose::CostChoice);
        assert_eq!(title(&play), COST);
        assert_eq!(buttons(&play), ["Cancel", "(Submit 0)", "Your Graveyard"]);
        if by_food {
            play.on(yours(&play, GOLDEN_EGG, ZoneName::Battlefield)[0]);
        } else {
            play.press(GRAVEYARD);
            let cards = play.view.players.you().graveyard.clone();
            for &slot in &cards[..3] {
                play.on(slot);
            }
        }
        play.press(ButtonId::Confirm);
        let asks = play.decision().prompt.purpose;
        assert!(!matches!(asks, Purpose::ExileCost | Purpose::Sacrifice));
        let left = play.view.players.you().graveyard.len();
        assert_eq!(left, if by_food { 5 } else { 1 });
    }
}

/// The open prompt must be for `purpose`.
fn asks(play: &Play, purpose: Purpose) {
    assert!(
        play.decision().prompt.is(purpose),
        "{:?}: {}",
        play.decision().prompt.purpose,
        play.prompt()
    );
}

/// "Forage or pay {B}" asks which first, with a button for each.
#[test]
fn forage_or_mana_asks_which_first() {
    let feed = || {
        let mut play = Play::scenario(
            &BASE
                .hand(P0, &[FEED_THE_CYCLE])
                .battlefield(P0, &[SWAMP, SWAMP, SWAMP, GOLDEN_EGG])
                .battlefield(P1, &[GRIZZLY_BEARS])
                .graveyard(P0, FOUR),
        );
        play.on(yours(&play, FEED_THE_CYCLE, ZoneName::Hand)[0]);
        if play.decision().prompt.is(Purpose::Target) {
            let bears = play.named(GRIZZLY_BEARS, ZoneName::Battlefield, Side::OPPONENT)[0];
            play.on(bears);
        }
        asks(&play, Purpose::CostChoice);
        assert_eq!(title(&play), "Choose an additional cost.");
        assert_eq!(buttons(&play), ["Forage.", "Pay {B}.", "Cancel"]);
        play
    };
    let mut paid = feed();
    paid.press(ButtonId::Option { index: 1 });
    assert_eq!(yours(&paid, GOLDEN_EGG, ZoneName::Battlefield).len(), 1);
    assert!(paid.decision().prompt.is(Purpose::Priority));

    let mut foraged = feed();
    foraged.press(ButtonId::Option { index: 0 });
    assert_eq!(title(&foraged), COST);
    foraged.on(yours(&foraged, GOLDEN_EGG, ZoneName::Battlefield)[0]);
    foraged.press(ButtonId::Confirm);
    assert!(foraged.decision().prompt.is(Purpose::Priority));
    assert_eq!(yours(&foraged, GOLDEN_EGG, ZoneName::Graveyard).len(), 1);
}

/// Thornvault Forager's mana ability asks the same question while a spell is paid for. The Food
/// makes no mana itself, so nothing but the forage can take it.
#[test]
fn a_mana_ability_that_forages_asks_the_question_of_a_cost() {
    for by_food in [true, false] {
        let mut play = Play::scenario(
            &BASE
                .hand(P0, &[HILL_GIANT])
                .battlefield(P0, &[THORNVAULT_FORAGER, FOREST, FOREST, CANDY_TRAIL])
                .graveyard(P0, FOUR),
        );
        play.on(yours(&play, HILL_GIANT, ZoneName::Hand)[0]);
        asks(&play, Purpose::ForageCost);
        assert_eq!(title(&play), COST);
        assert_eq!(buttons(&play), ["Cancel", "(Submit 0)", "Your Graveyard"]);
        if by_food {
            play.on(yours(&play, CANDY_TRAIL, ZoneName::Battlefield)[0]);
        } else {
            play.press(GRAVEYARD);
            let bears = yours(&play, GRIZZLY_BEARS, ZoneName::Graveyard)[0];
            let mut picks = yours(&play, PLAINS, ZoneName::Graveyard);
            picks.push(bears);
            for slot in picks {
                play.on(slot);
            }
        }
        play.press(ButtonId::Confirm);
        let decision = play.decision();
        assert!(
            !decision.prompt.is(Purpose::ForageCost) && !decision.prompt.is(Purpose::ExileCost),
            "asked again: {}",
            play.prompt()
        );
        // The mana's colors are the only thing left to choose.
        for _ in 0..2 {
            if play.decision().prompt.is(Purpose::ManaColor) {
                play.choose(|_| true);
            }
        }
        assert!(yours(&play, HILL_GIANT, ZoneName::Hand).is_empty());
        let left = play.view.players.you().graveyard.len();
        assert_eq!(left, if by_food { 5 } else { 1 });
    }
}
