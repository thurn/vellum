//! The choice of the form a creature enters in, of the chapter a Saga starts on, and of a counter
//! to remove from a player, which the session shows in the chooser of a modal ability's modes.

use vellum_cards::names::{
    COPY_ENCHANTMENT, CORRUPTED_SHAPESHIFTER, ETCHED_SLITH, ISLAND, LOVE_SONG_OF_NIGHT_AND_DAY,
    PHANTASMAL_IMAGE, PLAINS,
};
use vellum_engine::TurnStep;
use vellum_engine::card::Purpose;
use vellum_engine::state::CounterKind;
use vellum_scenario::{Counters, P0, P1, Scenario};
use vellum_session::prompt::{ButtonId, ShapeBody};
use vellum_session::protocol::{Candidate, Side, ZoneName};
use vellum_session::script::{Mark, Subject};

use crate::common::english;
use crate::play::Play;

const SHAPESHIFTERS: Scenario = Scenario::new("a Shapeshifter and a copy of it")
    .at(3, P0, TurnStep::PrecombatMain)
    .hand(P0, &[CORRUPTED_SHAPESHIFTER, PHANTASMAL_IMAGE])
    .battlefield(P0, &[ISLAND; 6])
    .library(P0, &[PLAINS; 6])
    .library(P1, &[PLAINS; 6]);

const SONGS: Scenario = Scenario::new("a Saga with read ahead and a copy of it")
    .at(3, P0, TurnStep::PrecombatMain)
    .hand(P0, &[LOVE_SONG_OF_NIGHT_AND_DAY, COPY_ENCHANTMENT])
    .battlefield(P0, &[PLAINS, PLAINS, PLAINS, ISLAND, ISLAND, ISLAND])
    .library(P0, &[PLAINS; 6])
    .library(P1, &[PLAINS; 6]);

const COUNTED: Scenario = Scenario::new("an opponent with energy and poison")
    .at(3, P0, TurnStep::BeginningOfCombat)
    .battlefield(P0, &[ETCHED_SLITH])
    .player_counters(
        P1,
        &[
            Counters {
                kind: CounterKind::Energy,
                count: 3,
            },
            Counters {
                kind: CounterKind::Poison,
                count: 2,
            },
        ],
    )
    .library(P0, &[PLAINS; 6])
    .library(P1, &[PLAINS; 6]);

/// Answers with the first choice, but for `picks`, until a question of `purpose` is open.
fn until(play: &mut Play, purpose: Purpose, pick: impl Fn(&Candidate) -> bool) {
    for _ in 0..12 {
        let decision = play.decision();
        if decision.prompt.is(purpose) {
            return;
        }
        let picked = decision.candidates.iter().any(|c| pick(&c.option));
        play.choose(|c| {
            if picked {
                pick(c)
            } else {
                *c == Candidate::Pass
            }
        });
    }
    panic!("no question of {purpose:?}");
}

/// The words of the open chooser: its heading, the line under it and its options.
fn words(play: &Play) -> (String, String, Vec<String>) {
    let prompt = &play.decision().prompt;
    let ShapeBody::Mode {
        selection: Some(selection),
        ..
    } = &prompt.body
    else {
        panic!("expected a chooser: {:?}", prompt.body);
    };
    let options = selection.options.iter().map(|o| english(&o.label));
    (
        english(&prompt.title),
        english(&prompt.subtitle),
        options.collect(),
    )
}

/// The power and toughness each permanent called `name` that I control has.
fn sizes(play: &Play, name: &str) -> Vec<(i64, i64)> {
    let mut found: Vec<_> = (play
        .named(name, ZoneName::Battlefield, Side::YOU)
        .into_iter())
    .map(|slot| {
        let pt = play.object(slot).pt.expect("a creature");
        (pt.power, pt.toughness)
    })
    .collect();
    found.sort_unstable();
    found
}

fn cast(play: &mut Play, name: &str) {
    let card = play.named(name, ZoneName::Hand, Side::YOU)[0];
    play.choose(|c| matches!(c, Candidate::Cast { slot, .. } if *slot == card));
}

#[test]
fn a_press_on_a_face_chooses_the_form_the_creature_enters_in() {
    let mut play = Play::scenario(&SHAPESHIFTERS);
    let card = play.named(CORRUPTED_SHAPESHIFTER, ZoneName::Hand, Side::YOU)[0];
    cast(&mut play, CORRUPTED_SHAPESHIFTER);
    until(&mut play, Purpose::Form, |_| false);
    let forms = [
        "3/3 with flying",
        "2/5 with vigilance",
        "0/12 with defender",
    ];
    let (title, subtitle, options) = words(&play);
    assert_eq!(
        (title.as_str(), subtitle.as_str()),
        ("Choose One", "Choose options.")
    );
    assert_eq!(options, forms);
    assert_eq!(play.decision().prompt.about, [card]);
    // One press answers, and the choice is not optional.
    let buttons: Vec<_> = (play.decision().prompt.buttons.iter())
        .map(|b| b.id)
        .collect();
    assert_eq!(buttons, [0, 1, 2].map(|index| ButtonId::Option { index }));
    play.press(ButtonId::Option { index: 2 });
    assert_eq!(sizes(&play, CORRUPTED_SHAPESHIFTER), [(0, 12)]);

    // A creature that enters as a copy shows the creature it copies, whose face says the forms.
    cast(&mut play, PHANTASMAL_IMAGE);
    let original = play.named(CORRUPTED_SHAPESHIFTER, ZoneName::Battlefield, Side::YOU)[0];
    until(&mut play, Purpose::EnterAsCopy, |_| false);
    play.choose(|c| *c == Candidate::Object { slot: original });
    until(&mut play, Purpose::Form, |c| *c == Candidate::Done);
    assert_eq!(words(&play).2, forms);
    assert_eq!(play.decision().prompt.about, [original]);
    play.press(ButtonId::Option { index: 0 });
    assert_eq!(sizes(&play, CORRUPTED_SHAPESHIFTER), [(0, 12), (3, 3)]);
}

#[test]
fn a_saga_with_read_ahead_and_a_copy_of_it_each_list_their_chapters() {
    let mut play = Play::scenario(&SONGS);
    let card = play.named(LOVE_SONG_OF_NIGHT_AND_DAY, ZoneName::Hand, Side::YOU)[0];
    cast(&mut play, LOVE_SONG_OF_NIGHT_AND_DAY);
    until(&mut play, Purpose::ReadAhead, |_| false);
    let chapters = [
        "I \u{2014} You and target opponent each draw two cards.",
        "II \u{2014} Create a 1/1 white Bird creature token with flying.",
        "III \u{2014} Put a +1/+1 counter on each of up to two target creatures.",
    ];
    let (title, subtitle, options) = words(&play);
    assert_eq!(
        (title.as_str(), subtitle.as_str()),
        ("Read Ahead", "Choose a starting chapter.")
    );
    assert_eq!(options, chapters);
    assert_eq!(play.decision().prompt.about, [card]);
    play.press(ButtonId::Option { index: 1 });

    // Its own card still says Copy Enchantment, so the Saga it copies shows the chapters.
    cast(&mut play, COPY_ENCHANTMENT);
    let original = play.named(LOVE_SONG_OF_NIGHT_AND_DAY, ZoneName::Battlefield, Side::YOU)[0];
    until(&mut play, Purpose::EnterAsCopy, |_| false);
    play.choose(|c| *c == Candidate::Object { slot: original });
    until(&mut play, Purpose::ReadAhead, |_| false);
    assert_eq!(words(&play).2, chapters);
    assert_eq!(play.decision().prompt.about, [original]);
}

#[test]
fn a_counter_to_remove_from_a_player_marks_the_player() {
    let mut play = Play::scenario(&COUNTED);
    let slith = play.named(ETCHED_SLITH, ZoneName::Battlefield, Side::YOU)[0];
    until(
        &mut play,
        Purpose::RemoveCounterKind,
        |c| matches!(c, Candidate::Attack { slot } if *slot == slith),
    );
    let (title, subtitle, options) = words(&play);
    assert_eq!(
        (title.as_str(), subtitle.as_str()),
        ("Choose One", "Remove a counter.")
    );
    assert_eq!(options, ["energy counter", "poison counter"]);
    let prompt = &play.decision().prompt;
    assert!(prompt.about.is_empty());
    let marked: Vec<_> = prompt.marks.iter().map(|m| (m.on, m.mark)).collect();
    let opponent = Subject::Player {
        player: Side::OPPONENT,
    };
    assert_eq!(marked, [(opponent, Mark::Selected)]);
    play.press(ButtonId::Option { index: 0 });
    let counters = |name: &str| {
        let player = play.view.players.at(Side::OPPONENT);
        let counter = player.named_counters.iter().find(|c| c.name == name);
        counter.map_or(0, |c| c.count)
    };
    assert_eq!((counters("energy"), counters("poison")), (2, 2));
}
