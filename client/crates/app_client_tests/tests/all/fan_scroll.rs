//! A chooser spreads its cards evenly when they fit. A longer fan follows each trackpad
//! event in the frame it arrives and skips drawing cards hidden in its end stacks.

use std::collections::HashMap;

use app_client::driver::Recording;
use app_client::{Client, Config, Input};
use game_probe::story::{Body, Story};
use glam::Vec2;
use kit_frame::frame::{Frame, Material, Role, StateBits};
use kit_probe::agent::checks::reachable;
use kit_scene::hit::hit;
use kit_ui::input::{
    Button, Input as DeviceInput, Insets, Modifiers, Pointer, PointerKind, PointerPhase, Tier,
};

use super::flat_layer::{context, fill_glyphs, pointer};

const TICK: u64 = 8_333_333;

fn captured_search(safe_area: Insets) -> (Client, u64) {
    captured_fan(
        include_str!("../../../game_table/stories/doomsday-library-fan-scroll.story"),
        safe_area,
    )
}

fn captured_fan(source: &str, safe_area: Insets) -> (Client, u64) {
    let story = Story::parse(source).expect("the chooser capture parses");
    let Body::Capture { capture, .. } = story.body else {
        panic!("the chooser story is a capture");
    };
    let mut client = Client::new(crate::test_data::data(), Config::LARGEST);
    client.set_looking(true);
    client.handle(Input::Device(DeviceInput::Surface {
        size: story.header.window,
        scale: capture.scale,
        safe_area,
    }));
    client.handle(Input::Device(DeviceInput::Tier(Tier::Enhanced)));
    for update in Recording(capture.messages).views().unwrap() {
        client.handle(Input::Update(Box::new(update)));
    }
    client.frame(0);
    fill_glyphs(&mut client);
    let mut now = 0;
    settle(&mut client, &mut now);
    (client, now)
}

fn settle(client: &mut Client, now: &mut u64) {
    for _ in 0..600 {
        *now += TICK;
        client.frame(*now);
    }
}

fn wheel(at: Vec2, dx: f32) -> Input {
    Input::Device(DeviceInput::Pointer(Pointer {
        id: 0,
        kind: PointerKind::Mouse,
        phase: PointerPhase::Wheel,
        position: at,
        button: Button::None,
        wheel: Vec2::new(dx, 0.0),
        modifiers: Modifiers::default(),
    }))
}

/// The most cards of the frame drawn at one place, and the card faces drawn in all.
fn stacking(frame: &Frame) -> (usize, usize) {
    let mut places: HashMap<[i32; 8], usize> = HashMap::new();
    for element in frame.resolved.iter().filter(|e| e.role == Role::Card) {
        #[expect(clippy::cast_possible_truncation, reason = "window points")]
        let key = element
            .corners
            .map(|c| [c.x.round() as i32, c.y.round() as i32]);
        *places.entry(key.concat().try_into().unwrap()).or_default() += 1;
    }
    let faces = (frame.draws.iter())
        .filter(|draw| draw.material == Material::Card as u8)
        .count();
    (places.into_values().max().unwrap_or(0), faces)
}

// The reachability check allows a card to be reached by scrolling. These two iPad
// choosers have room to expose every card at once, with equal spacing between centres.
#[test]
fn a_chooser_that_fits_spreads_every_card_evenly() {
    for (source, count) in [
        (
            include_str!("../../../game_table/stories/search-chooser-spacing.story"),
            7,
        ),
        (
            include_str!("../../../game_table/stories/reveal-chooser-spacing.story"),
            10,
        ),
    ] {
        let (client, _) = captured_fan(source, Insets::default());
        let mut centres: Vec<_> = client
            .last_frame()
            .resolved
            .iter()
            .filter(|card| card.role == Role::Card && card.state.has(StateBits::SHOWN))
            .map(|card| card.corners.iter().map(|point| point.x).sum::<f32>() / 4.0)
            .collect();
        centres.sort_by(f32::total_cmp);
        assert_eq!(centres.len(), count, "{centres:?}");
        assert!(client.table().tray_scroll(0).is_none(), "{centres:?}");
        let step = centres[1] - centres[0];
        let target = client.table().profile().data().checks.target_points;
        assert!(step >= target, "{centres:?}");
        for pair in centres.windows(2) {
            assert!((pair[1] - pair[0] - step).abs() < 1.0, "{centres:?}");
        }
    }
}

#[test]
fn library_fan_follows_the_trackpad_and_draws_no_buried_card() {
    let (mut client, mut now) = captured_search(Insets::default());
    let scroll = client.table().tray_scroll(0).expect("44 cards scroll");
    let region = scroll.region;
    let at = region.centre();
    // Before the fix, the 13 or so cards pressed together at each end of the fan were all drawn,
    // each with its glow, 64 card faces in all, and a frame drew them again for every wheel
    // event. A stack now draws its top card and the one under it.
    let mut worst = (0, 0);
    // Across the fan and back, in trackpad-sized steps, as the report's capture scrolled.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a few hundred steps"
    )]
    let steps = (scroll.limit / 40.0).ceil() as usize;
    for dx in [-40.0, 40.0] {
        for _ in 0..steps {
            let before = client.table().tray_scroll(0).unwrap().offset;
            client.handle(wheel(at, dx));
            now += TICK;
            client.prepare(now);
            let after = client.table().tray_scroll(0).unwrap().offset;
            let frame = client.frame(now);
            assert!(
                (after - (before - dx).clamp(0.0, scroll.limit)).abs() < 0.01,
                "the fan takes the whole wheel event in its frame: {before} then {after}"
            );
            let (most, faces) = stacking(frame);
            worst = (worst.0.max(most), worst.1.max(faces));
        }
    }
    println!("Most cards at one place, and card faces in a frame: {worst:?}");
    assert!(
        worst.0 <= 2,
        "a stack draws only its top and the card under it: {worst:?}"
    );
    assert!(
        worst.1 <= 40,
        "the fan draws only cards that show: {worst:?}"
    );
}

#[test]
fn a_rotated_card_near_the_end_of_the_fan_has_a_full_press_square() {
    for top in [0.0, 32.0] {
        let mut ctx = context();
        ctx.safe_area.top = top;
        let (mut client, mut now) = captured_search(ctx.safe_area);
        ctx.size = client.surface_size();
        let at = Vec2::new(864.0, 449.282_23);
        client.handle(pointer(PointerPhase::Move, at));
        settle(&mut client, &mut now);
        let scroll = client.table().tray_scroll(0).unwrap();
        client.handle(wheel(at, scroll.offset - scroll.limit + 16.0));
        for hover in [true, false] {
            if !hover {
                client.handle(pointer(PointerPhase::Leave, at));
            }
            settle(&mut client, &mut now);
            let frame = client.last_frame();
            assert_eq!(!frame.lifted.is_empty(), hover);
            assert!(
                !frame
                    .resolved
                    .iter()
                    .any(|e| e.state.has(StateBits::MOVING) || e.state.has(StateBits::HELD))
            );
            let mut resting = frame.clone();
            resting.swap_lifted();
            let index = resting
                .resolved
                .iter()
                .position(|e| e.role == Role::Card && e.id.0 == 17 && e.interactive)
                .expect("the card at the edge of the stack is still pressable");
            // Check the measured 24-point square independently of the reachability grid.
            for x in [480.6, 492.6, 504.6] {
                for y in [299.0, 311.0, 323.0] {
                    assert_eq!(
                        hit(&resting, Vec2::new(x, y)).map(|i| i as usize),
                        Some(index)
                    );
                }
            }
            let faults = reachable(frame, &ctx);
            assert!(faults.is_empty(), "top {top}, hover {hover}: {faults:?}");
        }
    }
}

/// A wheel event with both axes, as a trackpad swipe sends it.
fn swipe(at: Vec2, delta: Vec2) -> Input {
    Input::Device(DeviceInput::Pointer(Pointer {
        id: 0,
        kind: PointerKind::Mouse,
        phase: PointerPhase::Wheel,
        position: at,
        button: Button::None,
        wheel: delta,
        modifiers: Modifiers::default(),
    }))
}

#[test]
fn a_vertical_or_slanted_trackpad_swipe_scrolls_the_fan_by_its_larger_axis() {
    // A mostly vertical swipe carries a little sideways drift; the fan used to take only the
    // drift and barely moved.
    for (delta, expected) in [
        (Vec2::new(0.0, -40.0), 40.0),
        (Vec2::new(2.0, -40.0), 40.0),
        (Vec2::new(-40.0, 3.0), 40.0),
    ] {
        let (mut client, mut now) = captured_search(Insets::default());
        let scroll = client.table().tray_scroll(0).expect("44 cards scroll");
        let at = scroll.region.centre();
        // Start mid-fan so either direction has room.
        client.handle(swipe(at, Vec2::new(-scroll.limit / 2.0, 0.0)));
        settle(&mut client, &mut now);
        let before = client.table().tray_scroll(0).unwrap().offset;
        client.handle(swipe(at, delta));
        settle(&mut client, &mut now);
        let after = client.table().tray_scroll(0).unwrap().offset;
        assert!(
            (after - before - expected).abs() < 0.01,
            "swipe {delta}: the fan moved {} of {expected}",
            after - before
        );
    }
}
