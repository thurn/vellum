//! An Omen card: the choice between its two casts, and the Omen's way into its owner's library.

use crate::common::{english, views};
use crate::play::Play;
use vellum_cards::names::{
    BONECRUSHER_GIANT, DIRGUR_ISLAND_DRAGON, FORK, GRIZZLY_BEARS, ISLAND, MOUNTAIN,
};
use vellum_engine::card::FaceIx;
use vellum_engine::{Seat, TurnStep};
use vellum_protocol::prompt::ButtonId;
use vellum_protocol::protocol::{Candidate, Side, StackItem, ZoneName};
use vellum_protocol::script::Act;
use vellum_scenario::Action;
use vellum_scenario::prelude::{P0, P1, Resolve, Scenario};

const fn board(active: Seat, lands: &'static [&'static str]) -> Scenario {
    Scenario::new("omen")
        .at(3, active, TurnStep::PrecombatMain)
        .hand(P0, &[DIRGUR_ISLAND_DRAGON, BONECRUSHER_GIANT])
        .battlefield(P0, lands)
        .library(P0, &[ISLAND; 6])
        .library(P1, &[ISLAND; 6])
}

/// The title of the choice a click on `card` opens, and the face each of its options casts.
fn choice(play: &mut Play, card: &str) -> (String, Vec<u8>) {
    let slot = play.named(card, ZoneName::Hand, Side::YOU)[0];
    assert!(play.on(slot).is_some(), "the choice opens");
    let decision = play.decision();
    let faces = (decision.prompt.buttons.iter())
        .filter_map(|button| match button.id {
            ButtonId::Option { index } => Some(&decision.candidates[usize::from(index)].option),
            _ => None,
        })
        .map(|option| match option {
            Candidate::Cast { face, .. } => *face,
            other => panic!("expected a cast, not {other:?}"),
        })
        .collect();
    (english(&decision.prompt.title), faces)
}

/// Arena puts an Omen, and an Adventure, at the left of its creature, and only the choice of an
/// Omen has words of its own (`4_5h98ZoL50` 27:57.5, `SN9QFe2kM4Y` 42:44.0).
#[test]
fn the_choice_shows_the_omen_before_the_creature() {
    let lands = &[
        ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, MOUNTAIN, MOUNTAIN,
    ];
    let mut play = Play::scenario(&board(P0, lands));
    assert_eq!(
        choice(&mut play, DIRGUR_ISLAND_DRAGON),
        ("Omen".to_owned(), vec![1, 0])
    );
    let mut play = Play::scenario(&board(P0, lands));
    assert_eq!(
        choice(&mut play, BONECRUSHER_GIANT),
        ("Choose One".to_owned(), vec![1, 0])
    );
}

#[test]
fn a_click_casts_the_omen_when_the_creature_cannot_be_cast() {
    // The Omen asks for its target, so it is seen on the stack.
    let scenario = board(P0, &[ISLAND; 2]).battlefield(P1, &[GRIZZLY_BEARS]);
    let mut play = Play::scenario(&scenario);
    let card = play.named(DIRGUR_ISLAND_DRAGON, ZoneName::Hand, Side::YOU)[0];
    play.on(card);
    assert_eq!(play.object(card).zone, ZoneName::Stack);
    assert_eq!(play.object(card).name.as_deref(), Some("Skimming Strike"));
}

/// Both players see the card fly face up onto the library, and neither knows where it lies after
/// the shuffle.
#[test]
fn a_resolved_omen_flies_face_up_into_the_library() {
    const CAST: &[Action] = &[
        Action::cast_face(P0, DIRGUR_ISLAND_DRAGON, FaceIx::BACK),
        Resolve,
    ];
    let views = views(&board(P0, &[ISLAND; 2]).actions(CAST), |_, _, _| {});
    for seat in [0, 1] {
        let slot = (views.iter())
            .find_map(|frame| match *frame[seat].stack.first()? {
                StackItem::Spell { slot, .. } => Some(slot),
                StackItem::Ability { .. } => None,
            })
            .expect("the Omen is on the stack");
        let last = &views.last().expect("a view")[seat];
        let script = last.script.as_ref().expect("a script");
        let flown = (script.beats.iter().flatten())
            .find_map(|step| match &step.act {
                Act::Fly {
                    from: ZoneName::Stack,
                    object,
                    ..
                } if object.slot == slot => Some(object),
                _ => None,
            })
            .expect("the card flies from the stack");
        assert_eq!(flown.zone, ZoneName::Library);
        assert_eq!(flown.name.as_deref(), Some("Skimming Strike"));
        let hidden = |zone| (last.objects.iter()).filter(move |o| o.zone == zone);
        assert!(hidden(ZoneName::Library).all(|o| o.name.is_none()));
    }
}

/// A copy of an Omen is no card, so it ceases to exist as it leaves the stack, while the Omen
/// itself still goes to the library.
#[test]
fn a_copy_of_an_omen_never_reaches_the_library() {
    const CAST: &[Action] = &[
        Action::cast_face(P0, DIRGUR_ISLAND_DRAGON, FaceIx::BACK),
        Action::cast(P1, FORK),
        Resolve,
        Resolve,
    ];
    let scenario = board(P0, &[ISLAND; 2])
        .hand(P1, &[FORK])
        .battlefield(P1, &[MOUNTAIN; 2])
        .actions(CAST);
    let views = views(&scenario, |_, _, _| {});
    for seat in [0, 1] {
        let steps = (views.iter())
            .filter_map(|frame| frame[seat].script.as_ref())
            .flat_map(|script| script.beats.iter().flatten());
        let (mut flown, mut ceased) = (0, 0);
        for step in steps {
            match &step.act {
                Act::Fly { object, .. } if object.zone == ZoneName::Library => flown += 1,
                Act::Vanish {
                    from: ZoneName::Stack,
                    object: None,
                    ..
                } => ceased += 1,
                _ => {}
            }
        }
        assert_eq!((flown, ceased), (1, 1), "seat {seat}");
        let last = &views.last().expect("a view")[seat];
        assert!(last.script.as_ref().expect("a script").reset.is_none());
    }
}
