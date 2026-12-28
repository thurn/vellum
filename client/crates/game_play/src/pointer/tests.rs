//! Tests of how a hovered card rises.

use super::*;
use glam::{Vec2, Vec3};
use kit_base::data::Card;
use kit_base::geometry::Window;
use kit_space::camera::CameraData;

const HAND: Place = Place::Card {
    zone: ZoneName::Hand,
    side: Side::YOU,
    row: None,
};

#[test]
fn boxed_card_uses_box_rise_even_after_hand_hover() {
    let mut pointer = Pointer::EMPTY;
    let tuning =
        PointerTuning::parse(include_str!("../../../../../data/client/pointer.json")).unwrap();
    pointer.hover(Some(57), Some(Rise::Hand), 0, &tuning);
    pointer.hover(None, None, 20_000_000, &tuning);
    pointer.hover(Some(57), Some(Rise::Boxed), 40_000_000, &tuning);

    let camera = camera();
    let rest = Pose {
        position: Vec3::new(0.0, -200.0, 0.0),
        ..Pose::default()
    };
    let mut boxed_look = Look::new(rest, None, None, 0, true);
    look(
        &pointer,
        57,
        (HAND, false, true),
        (80_000_000, &camera),
        &tuning,
        &mut boxed_look,
    );

    let boxed_lift = pointer.lift(57, 80_000_000, &tuning);
    let rest_screen = camera.to_screen(rest.position);
    let drawn_screen = camera.to_screen(boxed_look.pose.position);
    assert!(boxed_lift > 0.0);
    assert!(
        (drawn_screen.y - rest_screen.y).abs() < 1.0,
        "rest={rest_screen:?} drawn={drawn_screen:?}"
    );
}

#[test]
fn tray_card_uses_tray_rise_even_after_hand_hover() {
    let mut pointer = Pointer::EMPTY;
    let tuning =
        PointerTuning::parse(include_str!("../../../../../data/client/pointer.json")).unwrap();
    pointer.hover(Some(57), Some(Rise::Hand), 0, &tuning);

    let camera = camera();
    let rest = Pose {
        position: Vec3::new(0.0, -200.0, 0.0),
        ..Pose::default()
    };
    let drawn = |in_tray| {
        let mut drawn = Look::new(rest, None, None, 0, true);
        look(
            &pointer,
            57,
            (HAND, in_tray, false),
            (1_000_000_000, &camera),
            &tuning,
            &mut drawn,
        );
        camera.card_box(&drawn.pose).0
    };
    let height = |corners: [Vec2; 4]| corners[3].distance(corners[0]);

    let resting = height(camera.card_box(&rest).0);
    let in_tray = height(drawn(true));
    assert!(
        in_tray < resting * 1.2,
        "resting={resting} in the tray={in_tray}, in the hand={}",
        height(drawn(false))
    );
    assert!(in_tray < height(drawn(false)));
}

#[test]
fn a_spell_restored_to_the_stack_does_not_keep_its_hand_lift() {
    let mut pointer = Pointer::EMPTY;
    let tuning =
        PointerTuning::parse(include_str!("../../../../../data/client/pointer.json")).unwrap();
    pointer.hover(Some(57), Some(Rise::Hand), 0, &tuning);
    pointer.hover(None, None, 1_000_000_000, &tuning);

    let camera = camera();
    let now = 1_010_000_000;
    assert!(pointer.lift(57, now, &tuning) > 0.0);
    let rest = camera.screen_pose(Vec2::new(0.7, 0.0), 400.0, Quat::IDENTITY, 0.3);
    let mut drawn = Look::new(rest, None, None, 0, false);
    let stack = Place::Card {
        zone: ZoneName::Stack,
        side: Side::YOU,
        row: None,
    };
    look(
        &pointer,
        57,
        (stack, false, false),
        (now, &camera),
        &tuning,
        &mut drawn,
    );

    assert_eq!(drawn.pose, rest);
    assert!(!StateBits(drawn.state).has(StateBits::RAISED));
}

fn camera() -> Camera {
    let card = Card::parse(include_str!("../../../../../data/client/card.json")).unwrap();
    Camera::fit(
        CameraData {
            pitch_degrees: 24.0,
            fov_degrees: 36.0,
            target: Vec3::ZERO,
            required: [Vec2::new(-500.0, -300.0), Vec2::new(500.0, 300.0)],
            card,
        },
        Window::default(),
    )
}
