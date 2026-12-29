//! Blight on the casting path the installed client uses, and the counter change both seats see.

use crate::common::{english, views};
use crate::play::{Play, card};
use vellum_cards::library::actions::blight::{IMMOLATIONS, STRIKES};
use vellum_cards::names::{
    GEIST_OF_THE_MOORS, GRIZZLY_BEARS, PLAINS, PORTABLE_HOLE, PYRRHIC_STRIKE, SERRA_ANGEL,
    SOUL_IMMOLATION, WETLAND_SAMBAR,
};
use vellum_scenario::{P0, P1, Scenario};
use vellum_session::prompt::{ButtonId, Click, Purpose, ShapeBody};
use vellum_session::protocol::{Candidate, Counter, Side, Status, ZoneName};
use vellum_session::script::{Act, Subject, Tally};

fn start(board: &Scenario) -> Play {
    Play::scenario(&board.library(P0, &[PLAINS; 6]).library(P1, &[PLAINS; 6]))
}

fn pick_one(play: &mut Play, count: u8, other: &str) {
    let prompt = &play.decision().prompt;
    assert!(prompt.is(Purpose::Blight), "{}", play.prompt());
    assert_eq!(english(&prompt.title), format!("Blight {count}"));
    assert!(matches!(&prompt.body, ShapeBody::Pick {
        tray, least: 1, most: 1, aim: None, ..
    } if tray.is_empty()));
    assert_eq!(prompt.marks.len(), 2);
    let small = play.named(WETLAND_SAMBAR, ZoneName::Battlefield, Side::YOU)[0];
    let large = play.named(other, ZoneName::Battlefield, Side::YOU)[0];
    for slot in [small, large] {
        assert!(prompt.marks.iter().any(|m| m.on == card(slot)));
    }
    assert!(
        prompt
            .buttons
            .iter()
            .any(|b| b.id == ButtonId::Confirm && !b.enabled)
    );
    assert!(!matches!(
        play.game.opponent_view().status,
        Status::Deciding { .. }
    ));
    play.on(large);
    play.on(small);
    let prompt = &play.decision().prompt;
    assert!(
        matches!(&prompt.body, ShapeBody::Pick { picked, .. } if picked.as_slice() == [card(small)])
    );
    assert!(
        prompt
            .buttons
            .iter()
            .any(|b| b.id == ButtonId::Cancel && b.enabled)
    );
    assert!(
        prompt
            .buttons
            .iter()
            .any(|b| b.id == ButtonId::Confirm && b.enabled)
    );
}

#[test]
fn optional_blight_names_the_cost_and_can_be_cancelled_after_picking() {
    let mut play = start(&STRIKES[0]);
    let before = *play.game.state();
    let log = play.game.replay().log.clone();
    let spell = play.named(PYRRHIC_STRIKE, ZoneName::Hand, Side::YOU)[0];
    play.on(spell);
    let buttons = &play.decision().prompt.buttons;
    assert_eq!(english(&buttons[0].label), "Cast Pyrrhic Strike");
    assert_eq!(
        english(&buttons[1].label),
        "Cast Pyrrhic Strike with blight 2"
    );
    play.press(buttons[1].id);
    let prompt = &play.decision().prompt;
    assert_eq!(english(&prompt.title), "Choose 2");
    let ShapeBody::Mode {
        selection: Some(modes),
        ..
    } = &prompt.body
    else {
        panic!("expected both modes");
    };
    assert_eq!(modes.remaining, 2);
    play.press(ButtonId::Option {
        index: modes.options[0].candidate.unwrap(),
    });
    assert_eq!(
        play.named(PYRRHIC_STRIKE, ZoneName::Stack, Side::YOU),
        [spell]
    );
    for name in [PORTABLE_HOLE, GEIST_OF_THE_MOORS] {
        let target = play.named(name, ZoneName::Battlefield, Side::OPPONENT)[0];
        assert!(play.decision().prompt.is(Purpose::Target));
        assert!(
            play.decision()
                .prompt
                .marks
                .iter()
                .any(|m| m.on == card(target))
        );
        play.on(target);
    }
    pick_one(&mut play, 2, GRIZZLY_BEARS);
    play.view = play.game.cancel().unwrap();
    assert_eq!(*play.game.state(), before);
    assert_eq!(play.game.replay().log, log);
    assert_eq!(
        play.named(PYRRHIC_STRIKE, ZoneName::Hand, Side::YOU),
        [spell]
    );
}

#[test]
fn no_creature_to_blight_goes_straight_to_one_mode() {
    let mut play = start(&STRIKES[0].battlefield(P0, &[PLAINS; 3]));
    let spell = play.named(PYRRHIC_STRIKE, ZoneName::Hand, Side::YOU)[0];
    play.on(spell);
    assert_eq!(english(&play.decision().prompt.title), "Choose One");
    assert!(play.decision().prompt.is(Purpose::Modes));
}

#[test]
fn blight_x_uses_the_greatest_toughness_even_when_the_smallest_creature_pays() {
    let mut play = start(&IMMOLATIONS[0]);
    let spell = play.named(SOUL_IMMOLATION, ZoneName::Hand, Side::YOU)[0];
    play.on(spell);
    let numbers = play.decision().candidates.iter().map(|c| match c.option {
        Candidate::Number { n } => n,
        _ => panic!("expected a value of X"),
    });
    assert_eq!(numbers.collect::<Vec<_>>(), [0, 1, 2, 3, 4]);
    play.click(Click::Number { n: 4, on: None });
    play.press(ButtonId::Confirm);
    pick_one(&mut play, 4, SERRA_ANGEL);
    play.press(ButtonId::Confirm);
    assert_eq!(
        play.named(WETLAND_SAMBAR, ZoneName::Graveyard, Side::YOU)
            .len(),
        1
    );
    let angel = play.named(SERRA_ANGEL, ZoneName::Battlefield, Side::YOU)[0];
    assert!(play.object(angel).counters.is_empty());
    assert_eq!(play.view.players.at(Side::OPPONENT).life, 16);
}

#[test]
fn both_seats_see_the_whole_blight_before_the_creature_dies() {
    let frames = views(&STRIKES[0], |_, _, _| {});
    for seat in [0, 1] {
        let acts: Vec<_> = frames
            .iter()
            .filter_map(|pair| pair[seat].script.as_ref())
            .flat_map(|script| script.beats.iter().flatten())
            .map(|step| &step.act)
            .collect();
        let (count, creature) = acts
            .iter()
            .enumerate()
            .find_map(|(i, act)| match act {
                Act::Count {
                    tally:
                        Tally::Counters {
                            counter: Counter::MinusOne,
                            object,
                            ..
                        },
                } if object.name.as_deref() == Some(WETLAND_SAMBAR) => Some((i, object)),
                _ => None,
            })
            .expect("the creature gets the counters");
        assert_eq!(creature.counters[0].count, 2);
        assert_eq!(creature.pt.map(|pt| pt.toughness), Some(-1));
        let gone = Subject::Object {
            slot: creature.slot,
        };
        let dies = acts
            .iter()
            .position(|act| matches!(act, Act::Vanish { subject, .. } if *subject == gone))
            .expect("the creature dies");
        assert!(count < dies);
        let last = &frames.last().unwrap()[seat];
        for name in [WETLAND_SAMBAR, PORTABLE_HOLE, GEIST_OF_THE_MOORS] {
            assert!(
                last.objects
                    .iter()
                    .any(|o| o.name.as_deref() == Some(name) && o.zone == ZoneName::Graveyard)
            );
        }
    }
}
