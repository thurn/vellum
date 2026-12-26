//! Endure, fabricate and riot: a yes or no in the rules, which the session shows as a chooser of
//! two faces that name the permanent getting the counters.

use vellum_cards::names::{
    FOREST, GRIZZLY_BEARS, MOUNTAIN, PLAINS, RHYTHM_OF_THE_WILD, VISIONARY_AUGMENTER,
    WARDEN_OF_THE_GROVE, ZHUR_TAA_GOBLIN,
};
use vellum_engine::TurnStep;
use vellum_engine::card::Purpose;
use vellum_engine::state::CounterKind;
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_session::prompt::{ButtonId, ShapeBody};
use vellum_session::protocol::{Candidate, Counter, Side, ZoneName};
use vellum_session::script::{Mark, Subject};

use crate::common::english;
use crate::play::Play;

const ENDURE: Scenario = Scenario::new("another creature endures 3")
    .at(3, P0, TurnStep::PrecombatMain)
    .hand(P0, &[GRIZZLY_BEARS])
    .permanents(
        P0,
        &[
            Permanent::new(WARDEN_OF_THE_GROVE).counters(CounterKind::PlusOne, 3),
            Permanent::new(FOREST),
            Permanent::new(FOREST),
        ],
    )
    .library(P0, &[PLAINS; 6])
    .library(P1, &[PLAINS; 6]);

const FABRICATE: Scenario = Scenario::new("fabricate 2")
    .at(3, P0, TurnStep::PrecombatMain)
    .hand(P0, &[VISIONARY_AUGMENTER])
    .battlefield(P0, &[PLAINS; 4])
    .library(P0, &[PLAINS; 6])
    .library(P1, &[PLAINS; 6]);

/// Casts `creature` and passes until the question of `purpose` is open.
fn asked(scenario: &Scenario, creature: &str, purpose: Purpose) -> Play {
    let mut play = Play::scenario(scenario);
    let card = play.named(creature, ZoneName::Hand, Side::YOU)[0];
    play.choose(|c| matches!(c, Candidate::Cast { slot, .. } if *slot == card));
    for _ in 0..8 {
        if play.decision().prompt.is(purpose) {
            return play;
        }
        play.choose(|c| *c == Candidate::Pass);
    }
    panic!("{creature} never asks");
}

/// The counters on the permanent called `name` and how many `token`s the player controls.
fn after(play: &Play, name: &str, token: &str) -> (u32, usize) {
    let slot = play.named(name, ZoneName::Battlefield, Side::YOU)[0];
    let counters = (play.object(slot).counters.iter())
        .find(|counter| counter.kind == Counter::PlusOne)
        .map_or(0, |counter| u32::try_from(counter.count).unwrap());
    let tokens = play.named(token, ZoneName::Battlefield, Side::YOU).len();
    (counters, tokens)
}

#[test]
fn a_press_on_a_face_puts_the_counters_or_creates_the_tokens() {
    for (scenario, creature, purpose, title, labels, token, tokens) in [
        (
            &ENDURE,
            GRIZZLY_BEARS,
            Purpose::Endure,
            "Endure 3",
            [
                "Put 3 +1/+1 counters on Grizzly Bears.",
                "Create a 3/3 white Spirit creature token.",
            ],
            "Spirit Token",
            1,
        ),
        (
            &FABRICATE,
            VISIONARY_AUGMENTER,
            Purpose::Fabricate,
            "Fabricate 2",
            [
                "Put 2 +1/+1 counters on Visionary Augmenter.",
                "Create 2 1/1 colorless Servo artifact creature tokens.",
            ],
            "Servo Token",
            2,
        ),
    ] {
        let mut play = asked(scenario, creature, purpose);
        let subject = play.named(creature, ZoneName::Battlefield, Side::YOU)[0];
        let prompt = &play.decision().prompt;
        assert_eq!(english(&prompt.title), title);
        assert_eq!(prompt.about, [subject]);
        let ShapeBody::Mode {
            selection: Some(selection),
            ..
        } = &prompt.body
        else {
            panic!("expected a chooser: {:?}", prompt.body);
        };
        let said: Vec<_> = (selection.options.iter())
            .map(|option| english(&option.label))
            .collect();
        assert_eq!(said, labels);
        let buttons: Vec<_> = (prompt.buttons.iter())
            .map(|button| (english(&button.label), button.primary))
            .collect();
        assert_eq!(buttons, labels.map(|label| (label.to_owned(), false)));
        // The chooser put aside shows which permanent it is about.
        let marked: Vec<_> = prompt.marks.iter().map(|m| (m.on, m.mark)).collect();
        assert_eq!(
            marked,
            [(Subject::Object { slot: subject }, Mark::Selected)]
        );
        let number = if purpose == Purpose::Endure { 3 } else { 2 };
        play.press(ButtonId::Option { index: 0 });
        assert_eq!(after(&play, creature, token), (number, 0));

        let mut play = asked(scenario, creature, purpose);
        play.press(ButtonId::Option { index: 1 });
        assert_eq!(after(&play, creature, token), (0, tokens));
    }
}

/// Zhur-Taa Goblin's own riot and the one Rhythm of the Wild grants it each ask (CR 702.136b: "If
/// a permanent has multiple instances of riot, each works separately.").
const TWO_RIOTS: Scenario = Scenario::new("a printed and a granted riot")
    .at(3, P0, TurnStep::PrecombatMain)
    .hand(P0, &[ZHUR_TAA_GOBLIN])
    .battlefield(P0, &[RHYTHM_OF_THE_WILD, MOUNTAIN, FOREST])
    .library(P0, &[PLAINS; 6])
    .library(P1, &[PLAINS; 6]);

#[test]
fn each_riot_offers_the_counter_beside_haste() {
    let mut play = asked(&TWO_RIOTS, ZHUR_TAA_GOBLIN, Purpose::Riot);
    for index in [0, 1] {
        let prompt = &play.decision().prompt;
        assert!(prompt.is(Purpose::Riot));
        assert_eq!(english(&prompt.title), "Riot");
        let labels: Vec<_> = (prompt.buttons.iter())
            .map(|button| (english(&button.label), button.primary))
            .collect();
        assert_eq!(
            labels,
            [
                "Put a +1/+1 counter on Zhur-Taa Goblin.",
                "Zhur-Taa Goblin gains haste.",
            ]
            .map(|label| (label.to_owned(), false))
        );
        play.press(ButtonId::Option { index });
    }
    assert_eq!(after(&play, ZHUR_TAA_GOBLIN, "Servo Token"), (1, 0));
}
