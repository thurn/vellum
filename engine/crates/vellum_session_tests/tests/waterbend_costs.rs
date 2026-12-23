//! The prompts of a waterbend cost paid while a spell resolves ("unless you waterbend {2}"):
//! whether to pay, and then the payment, answered by clicks.

use crate::play::Play;

use vellum_cards::names::{ISLAND, WATERBENDING_LESSON};
use vellum_cards::props;
use vellum_engine::TurnStep;
use vellum_engine::card::Purpose;
use vellum_scenario::{P0, P1, Scenario};
use vellum_session::prompt::ButtonId;
use vellum_session::protocol::{Candidate, ObjectId, Side, ZoneName};

const LESSON: Scenario = Scenario::new("unless you waterbend")
    .at(3, P0, TurnStep::PrecombatMain)
    .battlefield(
        P0,
        &[
            ISLAND,
            ISLAND,
            ISLAND,
            ISLAND,
            ISLAND,
            props::VANILLA.card,
            props::ARTIFACT.card,
        ],
    )
    .hand(P0, &[WATERBENDING_LESSON])
    .library(P0, &[ISLAND; 6])
    .library(P1, &[ISLAND; 6]);

fn mine(play: &Play, name: &str) -> ObjectId {
    play.named(name, ZoneName::Battlefield, Side::YOU)[0]
}

/// Casts the Lesson and plays on to its question.
fn asked() -> Play {
    let mut play = Play::scenario(&LESSON);
    play.choose(|c| matches!(c, Candidate::Cast { .. }));
    for _ in 0..4 {
        if play.decision().prompt.is(Purpose::UnlessPays) {
            break;
        }
        play.choose(|c| matches!(c, Candidate::Pass | Candidate::Plan { index: 0 }));
    }
    assert!(play.decision().prompt.is(Purpose::UnlessPays));
    play
}

#[test]
fn a_yes_opens_the_payment_and_two_taps_answer_it() {
    let mut play = asked();
    let question = play.prompt();
    // The yes doesn't say that the cost pays itself: it opens the payment.
    assert!(question.contains("Pay {2}"), "{question}");
    assert!(!question.contains("Auto Pay"), "{question}");
    assert_eq!(play.press(ButtonId::Option { index: 0 }), None);
    assert!(play.decision().prompt.is(Purpose::Waterbend));
    let creature = mine(&play, props::VANILLA.card);
    let artifact = mine(&play, props::ARTIFACT.card);
    let payment = play.on(creature).expect("half of the cost is left");
    assert!(payment.contains("Pay {1}."), "{payment}");
    assert_eq!(play.on(artifact), None, "the last pick answers");
    assert!(!play.decision().prompt.is(Purpose::Waterbend));
    for slot in [creature, artifact] {
        assert!(play.object(slot).tapped);
    }
    let hand = play.named(ISLAND, ZoneName::Hand, Side::YOU);
    assert_eq!(hand.len(), 3, "no card was discarded");
}

#[test]
fn auto_pay_pays_what_the_picks_leave_with_a_land() {
    let mut play = asked();
    assert_eq!(play.press(ButtonId::Option { index: 0 }), None);
    let creature = mine(&play, props::VANILLA.card);
    assert!(
        play.on(creature)
            .is_some_and(|p| p.contains("auto[Auto Pay]"))
    );
    assert_eq!(play.press(ButtonId::Auto), None);
    let artifact = mine(&play, props::ARTIFACT.card);
    assert!(!play.object(artifact).tapped);
    let hand = play.named(ISLAND, ZoneName::Hand, Side::YOU);
    assert_eq!(hand.len(), 3);
}
