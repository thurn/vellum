//! What the views, prompts and scripts say of a Room: which of its doors are unlocked, the
//! choice that a click on it opens, and the step in which a door is unlocked.

use vellum_cards::names::{
    ELEGANT_ROTUNDA, GRAND_ENTRYWAY, GRAND_ENTRYWAY_ELEGANT_ROTUNDA, PLAINS,
};
use vellum_engine::profile::Profile;
use vellum_engine::{Observation, State, TurnStep};
use vellum_scenario::prelude::{ME, P0, P1, Permanent, Resolve, Scenario};
use vellum_session::StopsSetting;
use vellum_session::checkpoint::Checkpoint;
use vellum_session::prompt::{ButtonId, ShapeBody};
use vellum_session::protocol::{
    Candidate, DoorSide, Facing, Moment, ObjectId, ObjectView, StackItem, Status, player_view,
};
use vellum_session::script::{Act, Mark, Stream};

use crate::common;
use crate::play::Play;

const ROOM: &str = GRAND_ENTRYWAY_ELEGANT_ROTUNDA;

/// A main phase of the first player with a Room, these doors of it unlocked, and `lands` Plains.
const fn room(left: bool, right: bool, lands: &'static [&'static str]) -> Scenario {
    let room: &'static [Permanent] = match (left, right) {
        (true, true) => const { &[Permanent::new(ROOM).doors(true, true)] },
        (true, false) => const { &[Permanent::new(ROOM).doors(true, false)] },
        (false, true) => const { &[Permanent::new(ROOM).doors(false, true)] },
        (false, false) => const { &[Permanent::new(ROOM).doors(false, false)] },
    };
    Scenario::new("a Room and mana for its doors")
        .at(3, P0, TurnStep::PrecombatMain)
        .permanents(P0, room)
        .battlefield(P0, lands)
        .library(P0, &[PLAINS; 6])
        .library(P1, &[PLAINS; 6])
}

/// Both players are told the names of both halves and which doors are unlocked. Its name is what
/// the rules say (CR 709.5), so none with both locked, and it is face up all the same.
#[test]
fn both_seats_see_which_doors_of_a_room_are_unlocked() {
    for (left, right, name) in [
        (false, false, None),
        (true, false, Some(GRAND_ENTRYWAY)),
        (false, true, Some(ELEGANT_ROTUNDA)),
        (true, true, Some(ROOM)),
    ] {
        let scenario = room(left, right, &[]);
        let (table, mut state) =
            vellum_scenario::position(&vellum_cards::CARDS, &scenario).unwrap();
        vellum_engine::rederive(&mut state, &table).unwrap();
        for viewer in [P0, P1] {
            let view = player_view(
                &table,
                Observation::new(&state, viewer),
                Moment::Playing,
                StopsSetting::SMART,
                &[],
            );
            let seen = view.objects.iter().find(|o| o.doors.is_some()).unwrap();
            let doors = seen.doors.as_ref().unwrap();
            assert_eq!(seen.name.as_deref(), name);
            assert_eq!(seen.other_face, None);
            assert_eq!(seen.facing, Facing::Up);
            assert_eq!((doors.left.unlocked, doors.right.unlocked), (left, right));
            assert_eq!(doors.left.name, GRAND_ENTRYWAY);
            assert_eq!(doors.right.name, ELEGANT_ROTUNDA);
            assert!(seen.printed_name().is_some(), "the client finds its card");
        }
    }
}

/// A board that a saved game is rebuilt from keeps which doors are unlocked.
#[test]
fn a_checkpoint_keeps_which_doors_are_unlocked() {
    for (left, right) in [(false, false), (true, false), (false, true), (true, true)] {
        let scenario = room(left, right, &[]);
        let (table, state) = vellum_scenario::position(&vellum_cards::CARDS, &scenario).unwrap();
        let saved = Checkpoint::of(&table, &state);
        let text = serde_json::to_string(&saved).unwrap();
        let loaded: Checkpoint = serde_json::from_str(&text).unwrap();
        let mut rebuilt = State::<vellum_engine::Small>::deal(&table, 5, Profile::EXACT).unwrap();
        loaded.arrange(&table, &mut rebuilt, 5).unwrap();
        let slot = rebuilt.battlefield()[0];
        assert_eq!(
            rebuilt.object(slot).face(),
            state.object(state.battlefield()[0]).face()
        );
        assert_eq!(
            Checkpoint::of(&table, &rebuilt).battlefield,
            saved.battlefield
        );
    }
}

fn the_room(play: &Play) -> &ObjectView {
    let Status::Deciding { .. } = play.view.status else {
        panic!("{:?}", play.view.status);
    };
    (play.view.objects.iter())
        .find(|o| o.doors.is_some())
        .expect("the Room")
}

/// The buttons that unlock a door, by their words, on the choice a click on the Room opens.
fn choices(play: &mut Play) -> Vec<(ButtonId, String)> {
    let slot: ObjectId = the_room(play).slot;
    let opened = play
        .on(slot)
        .expect("the choice opens, and nothing is unlocked");
    assert!(opened.starts_with("mode act"), "{opened}");
    let prompt = &play.decision().prompt;
    assert!(matches!(prompt.body, ShapeBody::Mode { .. }));
    (prompt.buttons.iter())
        .filter(|button| matches!(button.id, ButtonId::Option { .. }))
        .map(|button| (button.id, common::english(&button.label)))
        .collect()
}

/// A click never unlocks a door by itself, even the one door that can be: it opens a choice
/// whose button says "Unlock".
#[test]
fn a_click_on_a_room_with_one_door_to_unlock_asks_first() {
    let mut play = Play::scenario(&const { room(true, false, &[PLAINS; 3]) });
    let offered = choices(&mut play);
    let [(unlock, words)] = &offered[..] else {
        panic!("one door: {offered:?}");
    };
    assert_eq!(words, "Unlock");
    // The Room and the lands that pay glow meanwhile, and nothing else.
    let prompt = &play.decision().prompt;
    assert!(prompt.title.is_empty(), "the button says it all");
    let marked = |mark| prompt.marks.iter().filter(|m| m.mark == mark).count();
    assert_eq!((marked(Mark::Selected), marked(Mark::Suggested)), (1, 3));
    assert_eq!(prompt.marks.len(), 4);
    assert_eq!(play.press(*unlock), None);
    let doors = the_room(&play).doors.clone().unwrap();
    assert!(doors.left.unlocked && doors.right.unlocked);
}

/// With mana for either of two locked doors, each button is the name of its half.
#[test]
fn a_click_on_a_room_with_two_doors_to_unlock_names_the_halves() {
    let mut play = Play::scenario(&const { room(false, false, &[PLAINS; 3]) });
    let offered = choices(&mut play);
    let words: Vec<_> = offered.iter().map(|(_, words)| words.as_str()).collect();
    assert_eq!(words, [GRAND_ENTRYWAY, ELEGANT_ROTUNDA]);
    let left = |c: &Candidate| {
        matches!(
            c,
            Candidate::Unlock {
                door: DoorSide::Left,
                ..
            }
        )
    };
    assert!(play.decision().candidates.iter().any(|c| left(&c.option)));
}

/// The mana that unlocks a door streaks from its lands to the half with that door, together, for
/// both players.
#[test]
fn the_mana_that_unlocks_a_door_streaks_to_its_half() {
    const UNLOCKS: Scenario =
        room(true, false, &[PLAINS; 3]).actions(&[ME.unlocks(ROOM, ELEGANT_ROTUNDA)]);
    for seat in [0, 1] {
        let mut streaks = Vec::new();
        for frame in common::views(&UNLOCKS, |_, _, _| {}) {
            let script = frame[seat].script.iter();
            for beat in script.flat_map(|script| &script.beats) {
                let doors: Vec<_> = (beat.iter())
                    .filter_map(|step| match &step.act {
                        Act::Streak {
                            stream: Stream::Mana { .. },
                            door,
                            ..
                        } => Some(*door),
                        _ => None,
                    })
                    .collect();
                streaks.extend((!doors.is_empty()).then_some(doors));
            }
        }
        assert_eq!(streaks, [vec![Some(DoorSide::Right); 3]], "seat {seat}");
    }
}

/// Unlocking a door is one step of the script for both players, and the ability that triggers says
/// which door has it, by its half's name.
#[test]
fn a_door_is_unlocked_in_one_step_and_its_trigger_names_the_door() {
    const UNLOCKS: Scenario =
        room(false, true, &[PLAINS; 2]).actions(&[ME.unlocks(ROOM, GRAND_ENTRYWAY), Resolve]);
    let scripts = common::scripts(&UNLOCKS);
    for seat in [0, 1] {
        let steps = (scripts.iter())
            .map(|script| script[seat].matches("unlocks its left door").count())
            .sum::<usize>();
        assert_eq!(steps, 1, "{scripts:#?}");
    }
    let mut named = false;
    for frame in common::views(&UNLOCKS, |_, _, _| {}) {
        for view in &frame {
            for entry in &view.stack {
                let StackItem::Ability { door, name, .. } = entry else {
                    continue;
                };
                assert_eq!(*door, Some(DoorSide::Left));
                assert_eq!(name, GRAND_ENTRYWAY);
                named = true;
            }
        }
    }
    assert!(named, "the trigger went on the stack");
}
