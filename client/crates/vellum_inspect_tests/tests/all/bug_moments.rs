//! Bug reports whose fault no generic check can see, each replayed from the story written from
//! the report's own capture (`just client bug <report> --story <name>`), with the property the
//! player asked for asserted on the reported moment.
//!
//! These tests assert properties the generic checks cannot judge, such as how long script
//! steps wait for one another or how much of a reachable card is visible.

use kit_ui::input::Size;
use vellum_inspect::scene::Scene;
use vellum_protocol::protocol::Side;

/// The generic checks can locate the FPS monitor, but cannot tell whether its text
/// agrees with the tier used to draw the reported iPad game.
#[test]
fn the_tablet_fps_monitor_names_the_tier_being_drawn() {
    use app_client::Input;
    use kit_scene::SizeClass;
    use kit_ui::input::{Input as DeviceInput, Tier};

    let scene = Scene::open(
        "story/game_table/tablet-fps-monitor",
        Side::YOU,
        Some(SizeClass::Regular),
        Size {
            width: 1180.0,
            height: 820.0,
        },
        2.0,
    )
    .expect("open the captured iPad game");
    let Scene::Recording(mut page) = scene else {
        panic!("the iPad capture plays as a recording");
    };
    for (tier, shown, absent) in [
        (Tier::Baseline, "Baseline", "Enhanced"),
        (Tier::Enhanced, "Enhanced", "Baseline"),
        (Tier::Baseline, "Baseline", "Enhanced"),
    ] {
        page.give_input(Input::Device(DeviceInput::Tier(tier)));
        assert_eq!(page.frame().tier, tier);
        let label = |text| format!("region \"FPS monitor\" > text \"{text}\"");
        assert!(page.try_find(&label(shown)).is_ok(), "{}", page.tree());
        assert!(page.try_find(&label(absent)).is_err(), "{}", page.tree());
    }
}

/// Day's Undoing late in a game shuffled 58 cards from hands and graveyards into libraries in
/// one beat, one card every 0.33 s, about 19 s before its draws began. The capture's script
/// keeps the session's timings, so the test times its acts again as the session now does: the
/// graveyards' cards stagger no longer than a batch of draws, 1.5 s from first card to last.
#[test]
fn a_shuffle_of_many_cards_into_libraries_takes_a_moment() {
    use app_client::Input;
    use vellum_protocol::GameUpdate;
    use vellum_protocol::protocol::ZoneName;
    use vellum_protocol::script::{Act, Table, time_script};

    let window = Size {
        width: 1728.0,
        height: 1117.0,
    };
    let Ok(Scene::Recording(page)) = Scene::open(
        "story/game_table/days-undoing-batch",
        Side::YOU,
        None,
        window,
        1.0,
    ) else {
        panic!("the story plays as a recording");
    };
    let updates: Vec<&GameUpdate> = (page.inputs().iter())
        .filter_map(|input| match input {
            Input::Update(update) => Some(update.as_ref()),
            _ => None,
        })
        .collect();
    let flights = |update: &GameUpdate| {
        (update.view.script.iter())
            .flat_map(|script| script.beats.iter().flatten())
            .filter(|step| matches!(step.act, Act::Fly { .. }))
            .count()
    };
    let at = (1..updates.len())
        .max_by_key(|&index| flights(updates[index]))
        .expect("views");
    let script = updates[at]
        .view
        .script
        .as_ref()
        .expect("Day's Undoing's script");
    let timing = time_script(script, &Table::of(&updates[at - 1].view));
    let mut index = 0;
    let (mut piles, mut whole): (f64, f64) = (0.0, 0.0);
    for beat in &script.beats {
        let staggers = &timing[index..index + beat.len()];
        index += beat.len();
        if beat.len() > 50 {
            for (step, timing) in beat.iter().zip(staggers).take(beat.len() - 1) {
                whole += timing.stagger;
                if matches!(
                    step.act,
                    Act::Fly {
                        from: ZoneName::Graveyard,
                        ..
                    }
                ) {
                    piles += timing.stagger;
                }
            }
        }
    }
    assert!(
        piles > 0.0,
        "the capture holds a beat of more than 50 steps"
    );
    // The graveyards' cards go in 1.5 s at most; the hands' cards keep their own stagger, and
    // the whole beat staggers well under the 19 s it took.
    assert!(
        piles <= 1500.0 + 1e-6,
        "the graveyards' cards stagger {piles} ms"
    );
    assert!(whole <= 6000.0, "the beat staggers {whole} ms");
}

/// The generic reachability check passed even when the fan hid 74% of six cards. Leave
/// more of each face visible on the reported window, where all seven already took presses.
#[test]
fn the_landscape_tablet_hand_leaves_more_of_each_card_visible() {
    use kit_base::data::profiles::SizeClass;
    use kit_frame::frame::Role;
    use kit_scene::hit::covered;

    let window = Size {
        width: 1180.0,
        height: 820.0,
    };
    let mut scene = Scene::open(
        "story/game_table/landscape-tablet-hand",
        Side::YOU,
        Some(SizeClass::Regular),
        window,
        2.0,
    )
    .expect("the reported hand opens");
    scene
        .seek(&"end".parse().expect("the end moment"))
        .expect("the main-phase prompt rests");
    let frame = scene.frame();
    let cards: Vec<_> = frame
        .resolved
        .iter()
        .enumerate()
        .filter(|(_, card)| card.role == Role::Card && card.place.label() == "hand.yours")
        .collect();
    assert_eq!(cards.len(), 7);
    for (index, card) in cards {
        let hidden = covered(frame, u32::try_from(index).unwrap());
        assert!(
            hidden < 0.65,
            "{} is {:.0}% covered",
            frame.name(card.name),
            hidden * 100.0
        );
    }
}

/// On a landscape tablet, the viewer's hand stays centred horizontally under the life orb
/// (as on desktop) while staying clear of the turn button and leaving cards readable.
#[test]
fn the_tablet_hand_stays_centred_under_the_life_orb() {
    use kit_base::data::profiles::SizeClass;
    use kit_frame::frame::Role;
    use kit_scene::hit::covered;

    let window = Size {
        width: 1180.0,
        height: 820.0,
    };
    let mut scene = Scene::open(
        "story/game_table/tablet-hand-centred",
        Side::YOU,
        Some(SizeClass::Regular),
        window,
        2.0,
    )
    .expect("the reported tablet hand opens");
    scene
        .seek(&"2150ms".parse().expect("the reported moment"))
        .expect("the main-phase prompt rests");
    let frame = scene.frame();
    let cards: Vec<_> = frame
        .resolved
        .iter()
        .enumerate()
        .filter(|(_, card)| card.role == Role::Card && card.place.label() == "hand.yours")
        .collect();
    assert_eq!(cards.len(), 7);
    let (min_x, max_x) = cards
        .iter()
        .flat_map(|(_, card)| card.corners.iter())
        .fold((f32::INFINITY, f32::NEG_INFINITY), |(lo, hi), corner| {
            (lo.min(corner.x), hi.max(corner.x))
        });
    let midpoint = f32::midpoint(min_x, max_x);
    let screen_mid = window.width / 2.0;
    assert!(
        (midpoint - screen_mid).abs() < 5.0,
        "hand spans {min_x:.1}..{max_x:.1} (midpoint {midpoint:.1}), expected near {screen_mid:.1}"
    );
    assert!(min_x >= 0.0, "hand clips past left edge: {min_x:.1}");
    let next = frame
        .resolved
        .iter()
        .find(|el| el.role == Role::Button && frame.name(el.name) == "Next")
        .expect("the Next turn-action button is drawn");
    let next_left = next
        .corners
        .iter()
        .fold(f32::INFINITY, |lo, corner| lo.min(corner.x));
    assert!(
        max_x < next_left,
        "hand right edge {max_x:.1} overlaps Next button at {next_left:.1}"
    );
    for (index, card) in cards {
        let hidden = covered(frame, u32::try_from(index).unwrap());
        assert!(
            hidden < 0.65,
            "{} is {:.0}% covered",
            frame.name(card.name),
            hidden * 100.0
        );
    }
}

fn ribbon_point(
    frame: &kit_frame::frame::Frame,
    size: Size,
    draw: &kit_frame::frame::Draw,
    along: f32,
) -> glam::Vec2 {
    use glam::{Vec2, Vec4};
    let Size { width, height } = size;
    let m = &draw.model;
    let world = Vec4::new(
        m[0] * along + m[3],
        m[4] * along + m[7],
        m[8] * along + m[11],
        1.0,
    );
    let clip = frame.view_projection * world;
    let ndc = clip.truncate() / clip.w;
    Vec2::new((1.0 + ndc.x) * width, (1.0 - ndc.y) * height) * 0.5
}

/// The generic checks see the original curve. A kink introduced when the renderer
/// fits a straight head is visible only in the directions of the drawn segments.
#[test]
fn two_target_arcs_turn_smoothly_into_their_heads() {
    use app_client::driver::{Duration, Moment};
    use kit_frame::frame::{LineStyle, Vfx};
    use kit_scene::SizeClass;
    use kit_ui::input::Tier;

    let size = Size {
        width: 1180.0,
        height: 820.0,
    };
    let Scene::Recording(mut page) = Scene::open_in_tier(
        "story/game_table/two-target-arcs",
        Side::YOU,
        Some(SizeClass::Regular),
        size,
        2.0,
        Tier::Enhanced,
    )
    .unwrap() else {
        panic!("expected the captured game")
    };
    let at = page.now();
    let mut last_frame = [Vec::new(), Vec::new()];
    let mut fading = [false; 2];
    let mut settled = [false; 2];
    // Each arrow fades in over 33 ms. Sample at 60 Hz through both fades
    // and include the settled frame the player reported.
    for time in (0..=at).step_by(16_666_667).chain([at]) {
        page.seek(&Moment::At(Duration(time))).unwrap();
        let frame = page.frame();
        for (index, style) in [LineStyle::FriendlyTarget, LineStyle::HostileTarget]
            .into_iter()
            .enumerate()
        {
            let draws = |kind: Vfx| {
                frame.draws.iter().filter(move |draw| {
                    draw.is_vfx()
                        && draw.uv[3] == u16::from(style as u8)
                        && draw.tint[3] > 0
                        && draw.uv[0] == kind as u16
                })
            };
            let Some(head) = draws(Vfx::LineHead).next() else {
                assert!(last_frame[index].is_empty(), "{style:?} vanished at {time}");
                continue;
            };
            fading[index] |= head.tint[3] < u8::MAX;
            settled[index] |= time == at && head.tint[3] == u8::MAX;

            let direction = |draw| {
                (ribbon_point(frame, size, draw, 0.5) - ribbon_point(frame, size, draw, -0.5))
                    .normalize()
            };
            let segments: Vec<_> = draws(Vfx::LineRibbon).map(direction).collect();
            for [a, b] in segments.array_windows() {
                // The reported bend took almost 20 degrees in one join.
                let turn = a.angle_to(*b).abs().to_degrees();
                assert!(turn < 10.0, "{style:?} turns {turn} degrees at {time}");
            }
            let last = segments.last().expect("shaft behind the head");
            assert!(
                last.dot(direction(head)) > 0.9999,
                "{style:?} head points away from its shaft"
            );
            // The targets stay still while the arrows fade in.
            for (a, b) in segments.iter().zip(&last_frame[index]) {
                assert!(a.dot(*b) > 0.9999, "{style:?} changes direction at {time}");
            }
            last_frame[index] = segments;
        }
    }
    assert_eq!(fading, [true, true]);
    assert_eq!(settled, [true, true]);
}

/// The generic checks see the arrow's control points but cannot see where its rendered
/// ribbon enters the spearhead. Project the actual Enhanced draw records to check that join.
#[test]
fn the_battlefield_target_ribbon_meets_the_spearhead() {
    use kit_frame::frame::{LineStyle, Material, Role, Vfx, vfx};
    use kit_scene::SizeClass;
    use kit_ui::input::Tier;

    for (width, height, layout) in [
        (1728.0, 1117.0, SizeClass::Regular),
        (393.0, 759.0, SizeClass::Compact),
    ] {
        let mut scene = Scene::open_in_tier(
            "story/game_play/battlefield-target-arrow",
            Side::YOU,
            Some(layout),
            Size { width, height },
            2.0,
            Tier::Enhanced,
        )
        .expect("open the battlefield targeting capture");
        let frame = scene.frame();
        let arrow = frame
            .resolved
            .iter()
            .find(|element| element.role == Role::Arrow)
            .expect("the captured arrow");
        let draws = |kind: Vfx| {
            frame.draws.iter().filter(move |draw| {
                draw.material == Material::Vfx as u8
                    && draw.uv[0] == kind as u16
                    && draw.uv[3] == u16::from(LineStyle::HostileTarget as u8)
                    && draw.tint[3] > 0
            })
        };
        let project = |draw, along| ribbon_point(frame, Size { width, height }, draw, along);

        let head = draws(Vfx::LineHead).next().expect("one spearhead");
        let end = 0.5 / (1.0 + vfx::LINE_HEAD_PAD[0]);
        let tip = project(head, end);
        let rear = project(head, -end);
        let forward = (tip - rear).normalize();
        assert!(
            tip.distance(arrow.corners[3]) < 0.1,
            "{layout:?}: tip moved"
        );

        let wings = rear.lerp(tip, 0.32);
        let mut found_join = false;
        let mut found_tip = false;
        for segment in draws(Vfx::LineRibbon) {
            let start = project(segment, -0.5);
            let end = project(segment, 0.5);
            let step = end - start;
            if end.distance(tip) < 0.1 {
                found_tip = true;
                assert!(
                    step.normalize().dot(forward) > 0.99,
                    "{layout:?}: the terminal segment points away from the spearhead"
                );
            }
            // At the spearhead's wings, the shaft must run through its spine.
            let fraction = (wings - start).dot(forward) / step.dot(forward);
            if (0.0..=1.0).contains(&fraction) {
                let offset = (start.lerp(end, fraction) - wings).length();
                assert!(
                    offset < 1.0,
                    "{layout:?}: ribbon misses the spine by {offset:.1} points"
                );
                found_join = true;
            }
        }
        assert!(found_join, "{layout:?}: no ribbon crosses the head");
        assert!(found_tip, "{layout:?}: the ribbon stops short of the tip");
    }
}

/// The Doomsday report's "Order Cards" prompt, opened at the report's last view from the seat
/// and window it was filed from.
fn doomsday_order(story: &str, size: Size) -> Box<app_client::driver::Page> {
    let Ok(Scene::Recording(mut page)) = Scene::open(
        &format!("story/game_table/{story}"),
        Side::YOU,
        None,
        size,
        2.0,
    ) else {
        panic!("{story} plays as a recording");
    };
    page.seek(&"end".parse().expect("the end moment"))
        .expect("the order prompt rests");
    page
}

/// The engine that the Doomsday report came from sent its "Order Cards" prompt with the one
/// pile to order empty. The client laid a box out for one card with nothing in it, and wrote
/// "Bottom" and "Top" touching under it. Every generic check passed that frame: the box and
/// the words were on screen, apart and placed where the layout put them. Only the prompt says
/// that a box with no card in it holds nothing, so this test asserts it: an order with no
/// cards shows its words and its Done button alone.
#[test]
fn an_order_with_no_cards_holds_up_no_box() {
    let window = Size {
        width: 1728.0,
        height: 1117.0,
    };
    let mut page = doomsday_order("doomsday-order-empty-pile", window);
    let tree = page.tree();
    assert!(page.try_find("button \"Done\"").is_ok(), "{tree}");
    for absent in ["region \"Top\"", "text \"Bottom\"", "text \"Top\""] {
        assert!(page.try_find(absent).is_err(), "{absent} is drawn:\n{tree}");
    }
}

/// The same report replayed on the current engine (`just client app --replay`): the prompt
/// holds up exactly the five cards Doomsday kept, in one box, with "Bottom" under its left end
/// and "Top" under its right.
#[test]
fn doomsdays_order_holds_up_its_five_cards_between_bottom_and_top() {
    use kit_frame::frame::Role;

    let window = Size {
        width: 1600.0,
        height: 900.0,
    };
    let mut page = doomsday_order("doomsday-order-five", window);
    let tree = page.tree();
    let row = page.find("region \"Top\"").rect();
    let (bottom, top) = (
        page.find("text \"Bottom\"").rect(),
        page.find("text \"Top\"").rect(),
    );
    assert!(bottom.right() < top.x, "{tree}");
    assert!(bottom.y >= row.bottom(), "{tree}");
    let frame = page.frame();
    let mut held: Vec<(f32, String)> = (frame.resolved.iter())
        .filter_map(|card| {
            let centre = (card.corners[0] + card.corners[3]) / 2.0;
            let inside = (row.x..=row.right()).contains(&centre.x)
                && (row.y..=row.bottom()).contains(&centre.y);
            (card.role == Role::Card && card.place.label() == "library.yours" && inside)
                .then(|| (centre.x, frame.name(card.name).to_owned()))
        })
        .collect();
    held.sort_by(|a, b| a.0.total_cmp(&b.0));
    let held: Vec<String> = held.into_iter().map(|(_, name)| name).collect();
    assert_eq!(
        held,
        [
            "Lotus Petal",
            "Thassa's Oracle",
            "Flow State",
            "Street Wraith",
            "Lotus Petal"
        ],
        "{tree}"
    );
}

/// An autoplay game opened the bug report while a targeting arrow was on the table, and the
/// arrow was drawn across the report's Submit button. The overlap check missed it in a story
/// because the story's arrow ends before a sheet finishes opening, so open the sheet while the
/// arrow is still shown and require that the table built under it draws no arrow.
/// The recording is replayed on a fixed clock, so the result does not depend on machine load.
#[test]
fn an_open_sheet_hides_the_tables_target_arrow() {
    use kit_frame::frame::Role;

    let Ok(Scene::Recording(mut page)) = Scene::open(
        "story/game_play/battlefield-target-arrow",
        Side::YOU,
        None,
        Size {
            width: 1440.0,
            height: 900.0,
        },
        1.0,
    ) else {
        panic!("the battlefield targeting capture opens as a recording");
    };
    let arrows = |page: &mut app_client::driver::Page| {
        page.frame()
            .resolved
            .iter()
            .filter(|element| element.role == Role::Arrow)
            .count()
    };
    assert_eq!(
        arrows(&mut page),
        1,
        "the arrow shows before the sheet opens"
    );
    page.try_act(&"key Cmd+B".parse().expect("an action"))
        .expect("the bug report opens");
    // The frames read back for the report's picture are the frame on screen, arrow and all.
    // Once it has its picture, the report draws over that frame held beneath it, so the
    // arrow lies under the sheet, and the table built afresh under the sheet draws none.
    page.still();
    assert_eq!(
        arrows(&mut page),
        0,
        "no arrow is drawn under the open sheet"
    );
}

/// The generic checks allow two cards to cross. Here the two copies of Day's Undoing
/// already in hand must stay left of the three draws, even as the tray lifts the hand.
#[test]
fn the_put_back_tray_keeps_the_drawn_hand_in_order() {
    use app_client::driver::Duration;

    let window = Size {
        width: 1180.0,
        height: 820.0,
    };
    let Ok(Scene::Recording(mut page)) = Scene::open(
        "story/game_table/put-back-hand-order",
        Side::YOU,
        None,
        window,
        2.0,
    ) else {
        panic!("the captured hand plays as a recording");
    };
    page.seek(&"prompt:1".parse().unwrap()).unwrap();
    // Follow each copy by slot. The two Islands were drawn in descending slot order.
    for tick in 0..=25 {
        let xs =
            [41, 59, 37, 36, 35].map(|slot| page.find(&format!("card #{slot}")).rect().centre().x);
        assert!(
            xs.windows(2).all(|pair| pair[0] < pair[1]),
            "hand positions at tick {tick}: {xs:?}"
        );
        page.step(Duration::from_millis(16));
    }
    page.find("region \"Hand\"");
}
