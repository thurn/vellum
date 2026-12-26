//! A card with disguise: the choice between its two casts, what each player is told of the
//! face-down spell, and the permanent turning face up.

use crate::common::{english, views};
use crate::play::Play;
use vellum_cards::names::{GRIZZLY_BEARS, ISLAND, PLAINS, UNYIELDING_GATEKEEPER};
use vellum_engine::card::FaceIx;
use vellum_engine::{Seat, TurnStep};
use vellum_protocol::prompt::{ButtonId, ShapeBody};
use vellum_protocol::protocol::{Facing, Side, ZoneName};
use vellum_protocol::script::Act;
use vellum_scenario::Action;
use vellum_scenario::prelude::{P0, P1, Permanent, Resolve, Scenario};

const fn board(lands: &'static [&'static str]) -> Scenario {
    Scenario::new("disguise")
        .at(3, Seat::P0, TurnStep::PrecombatMain)
        .hand(P0, &[UNYIELDING_GATEKEEPER])
        .battlefield(P0, lands)
        .library(P0, &[ISLAND; 6])
        .library(P1, &[ISLAND; 6])
}

/// Each way a click on the card offers: whether it can be used, and the lines above it.
fn ways(lands: &'static [&'static str]) -> Vec<(ButtonId, bool, Vec<String>)> {
    let mut play = Play::scenario(&board(lands));
    let slot = play.named(UNYIELDING_GATEKEEPER, ZoneName::Hand, Side::YOU)[0];
    assert!(play.on(slot).is_some(), "the choice opens");
    let prompt = &play.decision().prompt;
    assert_eq!(english(&prompt.title), "Choose One");
    let ShapeBody::Mode { displays, .. } = &prompt.body else {
        panic!("a choice of ways");
    };
    (prompt.buttons.iter())
        .filter(|button| matches!(button.id, ButtonId::Option { .. } | ButtonId::Face { .. }))
        .map(|button| {
            let lines = (displays.iter())
                .filter(|display| display.button == button.id)
                .flat_map(|display| &display.captions)
                .map(|caption| format!("{} {}", english(&caption.heading), english(&caption.name)))
                .collect();
            (button.id, button.enabled, lines)
        })
        .collect()
}

/// Arena shows both ways, the face-up card at the left, even when one can't be paid for
/// (`VBLoMG5n7uQ` 23:23.5).
#[test]
fn the_choice_shows_the_cast_with_disguise_beside_the_card() {
    let captions = [vec![], vec!["Cast With Disguise".to_owned()]];
    let both = ways(&[PLAINS; 3]);
    assert_eq!(
        both.iter().map(|way| way.1).collect::<Vec<_>>(),
        [true, true]
    );
    assert_eq!([both[0].2.clone(), both[1].2.clone()], captions);
    let face_up = ways(&[PLAINS; 2]);
    assert_eq!(
        face_up.iter().map(|way| way.1).collect::<Vec<_>>(),
        [true, false]
    );
    assert_eq!([face_up[0].2.clone(), face_up[1].2.clone()], captions);
    let down = FaceIx::DOWN_WARD.get();
    assert_eq!(face_up[1].0, ButtonId::Face { face: down });
    // Three Islands pay for the face-down cast alone.
    let face_down = ways(&[ISLAND; 3]);
    assert_eq!(
        face_down.iter().map(|way| way.1).collect::<Vec<_>>(),
        [false, true]
    );
}

/// The caster may look at their face-down spell, and the other player learns only its ward.
#[test]
fn the_opponent_sees_a_face_down_spells_ward_and_not_its_name() {
    const CAST: &[Action] = &[Action::cast_face(
        P0,
        UNYIELDING_GATEKEEPER,
        FaceIx::DOWN_WARD,
    )];
    let views = views(&board(&[PLAINS; 3]).actions(CAST), |_, _, _| {});
    let last = views.last().expect("a view");
    let spells = [0, 1].map(|seat: usize| {
        (last[seat].objects.iter())
            .find(|object| object.zone == ZoneName::Stack)
            .expect("the spell")
    });
    for spell in spells {
        assert_eq!(spell.facing, Facing::Down);
        assert_eq!(spell.ward.as_deref(), Some("Ward {2}"));
    }
    assert_eq!(spells[0].name.as_deref(), Some(UNYIELDING_GATEKEEPER));
    assert_eq!(spells[1].name, None);
}

/// Turning Gatekeeper face up, its trigger and the trigger's resolution come in one view. The
/// card turns over once, after the lands tap and before the trigger goes on the stack
/// (`VBLoMG5n7uQ` 58:39.0), and it never leaves the battlefield.
#[test]
fn a_permanent_turns_over_before_the_ability_that_triggers_on_it() {
    const TURN_UP: &[Action] = &[
        Action::TurnFaceUp {
            player: P0,
            card: UNYIELDING_GATEKEEPER,
        },
        Resolve,
    ];
    const DISGUISED: &[Permanent] = &[Permanent::new(UNYIELDING_GATEKEEPER).face_down()];
    let scenario = Scenario::new("turned up")
        .permanents(P0, DISGUISED)
        .battlefield(P0, &[PLAINS; 2])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[ISLAND; 6])
        .library(P1, &[ISLAND; 6])
        .actions(TURN_UP);
    let views = views(&scenario, |_, _, _| {});
    for seat in [0, 1] {
        let steps: Vec<&str> = (views.iter())
            .filter_map(|frame| frame[seat].script.as_ref())
            .flat_map(|script| script.beats.iter().flatten())
            .filter_map(|step| match &step.act {
                Act::Tap { .. } => Some("tap"),
                Act::Flip { object } => {
                    assert_eq!(object.zone, ZoneName::Battlefield);
                    assert_eq!(object.name.as_deref(), Some(UNYIELDING_GATEKEEPER));
                    Some("flip")
                }
                Act::Emerge { .. } => Some("trigger"),
                _ => None,
            })
            .collect();
        assert_eq!(steps, ["tap", "tap", "flip", "trigger"], "seat {seat}");
    }
}

/// Chalice can counter the spell before either player gets another decision. Join
/// the cast and resolution as the session does when it sends them in one update.
#[test]
fn a_countered_spell_stays_face_down_until_it_leaves_the_stack() {
    use crate::common::views_heard;
    use vellum_cards::names::{ABZAN_GUIDE, CHALICE_OF_THE_VOID};
    use vellum_session::script::Screen;

    const MORPH: &[Action] = &[Action::cast_face(P0, ABZAN_GUIDE, FaceIx::DOWN), Resolve];
    const DISGUISE: &[Action] = &[
        Action::cast_face(P0, UNYIELDING_GATEKEEPER, FaceIx::DOWN_WARD),
        Resolve,
    ];
    for (hand, actions, ward) in [
        (&[ABZAN_GUIDE], MORPH, None),
        (&[UNYIELDING_GATEKEEPER], DISGUISE, Some("Ward {2}")),
    ] {
        let scenario = Scenario::new("Chalice counters the face-down spell")
            .hand(P0, hand)
            .battlefield(P0, &[ISLAND; 3])
            .battlefield(P1, &[CHALICE_OF_THE_VOID])
            .actions(actions);
        let frames = views_heard(&scenario, |_, _, _| {});
        for seat in [0, 1] {
            let mut screen = Screen::default();
            let (first, start) = &frames[0][seat];
            screen.script(first, start);
            let (cast, mut heard) = frames[1][seat].clone();
            let (mut after, resolved) = frames[2][seat].clone();
            let offset = cast.events.len();
            after.events.splice(..0, cast.events);
            heard.causes.extend(resolved.causes);
            heard.together.extend(resolved.together);
            heard
                .moves
                .extend(resolved.moves.into_iter().map(|(i, m)| (offset + i, m)));
            heard.stack = resolved.stack;
            let script = screen.script(&after, &heard);
            let spell = script
                .beats
                .iter()
                .flatten()
                .find_map(|step| match &step.act {
                    Act::Fly { object, .. } if object.zone == ZoneName::Stack => Some(object),
                    _ => None,
                })
                .expect("the spell flies to the stack");
            assert_eq!(spell.facing, Facing::Down);
            assert_eq!(spell.name.as_deref(), (seat == 0).then_some(hand[0]));
            assert_eq!(spell.ward.as_deref(), ward);
            assert_eq!(
                spell.pt.as_ref().map(|pt| (pt.power, pt.toughness)),
                Some((2, 2))
            );
            if seat != 0 {
                assert!(spell.other_face.is_none() && spell.printing.is_none());
            }
            assert!(after.objects.iter().any(|o| o.slot == spell.slot
                && o.zone == ZoneName::Graveyard
                && o.name.as_deref() == Some(hand[0])));
        }
    }
}
