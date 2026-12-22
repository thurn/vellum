use glam::{Affine3A, Vec2};
use kit_base::geometry::{Window, plane::ScreenPlane};
use kit_base::pose::Curve;
use kit_frame::frame::{Frame, FrameBuilder, Resolved};
use kit_ui::element::{
    Element, Position, Presence, Property, Timing, Transition, column, row, text,
};
use kit_ui::input::Tier;
use kit_ui::layout::Layer;

const MS: u64 = 1_000_000;
const LINEAR: Timing = Timing::new(100.0, 0.0, Curve::LINEAR);
const DELAYED: Timing = Timing::new(100.0, 20.0, Curve::LINEAR);
const FADE: Presence = Presence::fade(LINEAR);
const OPACITY: &[Transition] = &[Transition::new(Property::Opacity, DELAYED)];
const WIDTH: &[Transition] = &[Transition::new(Property::Width, LINEAR)];
const PAINT: &[Transition] = &[
    Transition::new(Property::Color, LINEAR),
    Transition::new(Property::Background, DELAYED),
];

fn draw(layer: &Layer) -> Frame {
    let mut frame = Frame::with_capacity(32, 256, 256);
    frame.looking = true;
    let mut builder = FrameBuilder::new(&mut frame, Tier::Baseline, crate::card());
    let camera = ScreenPlane::new(Affine3A::IDENTITY, Window::default(), 1.0, 1.0);
    layer.write(&mut builder, &camera, true);
    builder.finish();
    frame
}

fn element<'a>(frame: &'a Frame, name: &str) -> &'a Resolved {
    frame
        .resolved
        .iter()
        .find(|element| frame.name(element.name) == name)
        .expect("the element is drawn")
}

fn close(actual: f32, expected: f32) {
    assert!((actual - expected).abs() < 0.001, "{actual} != {expected}");
}

fn started(tree: Element) -> Layer {
    let mut layer = Layer::new();
    layer.show(Some(tree));
    layer.tick(0);
    layer.tick(MS);
    layer.take_work();
    layer
}

fn label(opacity: f32) -> Element {
    text("Label").opacity(opacity).transition(OPACITY)
}

#[test]
fn matching_an_unchanged_label_counts_work_without_layout() {
    let mut layer = started(label(1.0));
    assert_eq!(layer.take_reconciled(), 1);
    layer.show(Some(label(1.0)));
    assert_eq!(layer.take_work(), (0, 0));
    assert_eq!(layer.take_reconciled(), 1);
    assert_eq!(layer.take_reconciled(), 0);
}

#[test]
fn opacity_changes_after_its_delay_without_laying_out_text() {
    let mut layer = started(label(1.0));
    layer.show(Some(label(0.0)));
    assert_eq!(layer.take_work(), (0, 0), "only the text's opacity changed");

    let begun = layer.tick(10 * MS);
    assert!(begun.began && begun.moving);
    assert_eq!(begun.length, 120 * MS);
    layer.tick(30 * MS);
    close(element(&draw(&layer), "Label").opacity, 1.0);
    layer.tick(80 * MS);
    close(element(&draw(&layer), "Label").opacity, 0.5);
    assert!(!layer.tick(130 * MS).moving);
    close(element(&draw(&layer), "Label").opacity, 0.0);
    assert_eq!(layer.take_work(), (0, 0));
}

#[test]
fn a_new_target_uses_the_last_drawn_opacity_as_its_start() {
    let mut layer = started(label(1.0));
    layer.show(Some(label(0.0)));
    layer.tick(5 * MS);
    layer.tick(50 * MS);
    let before = element(&draw(&layer), "Label").opacity;
    close(before, 0.75);

    layer.show(Some(label(0.5)));
    layer.tick(60 * MS);
    close(element(&draw(&layer), "Label").opacity, before);
    layer.tick(130 * MS);
    close(element(&draw(&layer), "Label").opacity, 0.625);
}

#[test]
fn a_removed_subtree_is_painted_during_its_leave_and_cannot_take_presses() {
    let tree = |child| {
        row()
            .name("Screen")
            .width(200.0)
            .height(120.0)
            .children(child)
    };
    let child = row()
        .name("Leaving")
        .width(80.0)
        .height(50.0)
        .background([40, 40, 40, 255])
        .child(text("Action").on_press(1_u32))
        .leave(FADE);
    let mut layer = started(tree(Some(child)));
    let frame = draw(&layer);
    let action = element(&frame, "Action");
    let point = (action.corners[0] + action.corners[2]) / 2.0;
    assert!(layer.press_at(point, true).is_some());

    layer.show(Some(tree(None)));
    layer.take_work();
    layer.tick(10 * MS);
    layer.tick(60 * MS);
    let fading = draw(&layer);
    let orphan = element(&fading, "Action");
    assert_eq!(orphan.id, action.id);
    assert_eq!(orphan.corners, action.corners);
    close(orphan.opacity, 0.5);
    assert!(!orphan.interactive);
    assert!(layer.press_at(point, true).is_none());
    assert!(!layer.tick(110 * MS).moving);
    assert_eq!(draw(&layer).resolved.len(), 1);
    assert_eq!(layer.take_work(), (0, 0));
}

#[test]
fn translation_and_scale_on_enter_move_the_contents_and_hit_boxes_together() {
    const ENTER: Presence = Presence {
        translation: Some(Vec2::new(100.0, 0.0)),
        scale: Some(0.5),
        ..Presence::new(LINEAR)
    };
    let initial = || row().name("Screen").width(200.0).height(120.0);
    let mut layer = started(initial());
    layer.show(Some(
        initial().child(
            row()
                .name("Panel")
                .width(80.0)
                .height(50.0)
                .enter(ENTER)
                .child(
                    row()
                        .name("Action")
                        .width(80.0)
                        .height(50.0)
                        .on_press(1_u32),
                ),
        ),
    ));
    layer.tick(10 * MS);
    let entering = draw(&layer);
    layer.tick(110 * MS);
    let resting = draw(&layer);
    let before = element(&entering, "Action").corners;
    let after = element(&resting, "Action").corners;
    close(before[0].x - after[0].x, 120.0);
    close(before[1].x - before[0].x, 40.0);
    let centre = (before[0] + before[2]) / 2.0;
    assert!(
        layer.press_at(centre, true).is_none(),
        "the action has moved"
    );
    let centre = (after[0] + after[2]) / 2.0;
    assert!(layer.press_at(centre, true).is_some());
}

#[test]
fn an_absolute_box_interpolates_its_width_without_reflowing_its_sibling() {
    let screen = |width| {
        row()
            .name("Screen")
            .width(300.0)
            .height(200.0)
            .child(
                row()
                    .name("Panel")
                    .position(Position::Absolute)
                    .width(width)
                    .height(50.0)
                    .background([40, 40, 40, 255])
                    .transition(WIDTH),
            )
            .child(text("Sibling"))
    };
    let mut layer = started(screen(40.0));
    let before = draw(&layer);
    layer.show(Some(screen(100.0)));
    layer.take_work();
    layer.tick(10 * MS);
    layer.tick(60 * MS);
    let halfway = draw(&layer);
    let corners = element(&halfway, "Panel").corners;
    close(corners[1].x - corners[0].x, 70.0);
    assert_eq!(
        element(&before, "Sibling").corners,
        element(&halfway, "Sibling").corners
    );
    assert_eq!(layer.take_work(), (0, 0));
}

#[test]
fn foreground_and_background_have_independent_timing() {
    let panel = |ink, background| {
        text("Label")
            .color(ink)
            .background(background)
            .transition(PAINT)
    };
    let mut layer = started(panel([0, 0, 0, 255], [40, 40, 40, 255]));
    layer.show(Some(panel([100, 0, 0, 255], [140, 40, 40, 255])));
    layer.tick(5 * MS);
    layer.tick(55 * MS);
    let frame = draw(&layer);
    let look = &frame.looks.elements[0];
    assert_eq!(look.color, [50, 0, 0, 255]);
    assert_eq!(look.background, Some([70, 40, 40, 255]));
    assert_eq!(layer.take_work(), (0, 0));
}

// Generic UI checks on static stories only inspect resting frames, so a mid-slide layout resize
// requires ticking the retained layer directly.
#[test]
fn resizing_a_sliding_container_stops_its_slide_so_a_new_child_aligns_with_siblings() {
    let screen = |show_first: bool, show_detail: bool| {
        let mut second = column().name("Second").layout_slide(LINEAR).child(
            row()
                .name("Action")
                .width(120.0)
                .height(50.0)
                .layout_slide(LINEAR)
                .on_press(1_u32),
        );
        if show_detail {
            second = second.child(
                row()
                    .name("Detail")
                    .width(120.0)
                    .height(30.0)
                    .layout_slide(LINEAR),
            );
        }
        column()
            .name("Screen")
            .width(200.0)
            .height(300.0)
            .children(show_first.then(|| row().name("First").width(120.0).height(100.0)))
            .child(second)
    };
    let mut layer = started(screen(true, false));
    // Remove `First` so `Second` and `Action` slide up from `Screen.top + 100` toward `Screen.top`.
    layer.show(Some(screen(false, false)));
    layer.tick(10 * MS);
    layer.tick(60 * MS);
    let sliding = draw(&layer);
    let screen_top = element(&sliding, "Screen").corners[3].y;
    assert!(element(&sliding, "Action").corners[3].y > screen_top + 20.0);

    // Add `Detail` while `Second` and `Action` are still mid-slide. Both must stop sliding so
    // `Detail` sits directly below `Action` instead of overlapping it.
    layer.show(Some(screen(false, true)));
    layer.tick(70 * MS);
    let frame = draw(&layer);
    let second = element(&frame, "Second");
    let action = element(&frame, "Action");
    let detail = element(&frame, "Detail");
    close(action.corners[3].y, second.corners[3].y);
    close(action.corners[0].y, action.corners[3].y + 50.0);
    close(detail.corners[3].y, action.corners[0].y);
    close(detail.corners[0].y, detail.corners[3].y + 30.0);
    let centre = (action.corners[0] + action.corners[2]) / 2.0;
    assert!(layer.press_at(centre, true).is_some());
}

// A settings row whose toggle changed width while the sheet's rows were still sliding in left
// the toggle at its final place and the row above it still sliding, so the two overlapped.
#[test]
fn a_descendant_changing_size_stops_the_slide_of_the_rows_around_it() {
    let screen = |show_first: bool, toggle_width: f32| {
        let setting = |name: &'static str, width: f32| {
            column().name(name).layout_slide(LINEAR).child(
                row()
                    .layout_slide(LINEAR)
                    .child(row().width(width).height(48.0).layout_slide(LINEAR)),
            )
        };
        column()
            .name("Screen")
            .width(200.0)
            .height(400.0)
            .children(show_first.then(|| row().name("First").width(120.0).height(100.0)))
            .child(setting("Upper", 90.0))
            .child(setting("Lower", toggle_width))
    };
    let mut layer = started(screen(true, 90.0));
    // Remove `First` so both rows slide up from 100 points below their places.
    layer.show(Some(screen(false, 90.0)));
    layer.tick(10 * MS);
    layer.tick(60 * MS);
    let sliding = draw(&layer);
    let top = element(&sliding, "Screen").corners[3].y;
    assert!(element(&sliding, "Upper").corners[3].y > top + 20.0);

    // Widen the lower toggle mid-slide: the upper row must take its place at once too, or it
    // would still be sliding through the lower row.
    layer.show(Some(screen(false, 96.0)));
    layer.tick(70 * MS);
    let frame = draw(&layer);
    let (upper, lower) = (element(&frame, "Upper"), element(&frame, "Lower"));
    close(upper.corners[3].y, top);
    close(lower.corners[3].y, top + 48.0);
}

// The layout checks see the same occupied row when two complete strokes fade in.
// Follow the tip of each stroke to distinguish drawing from fading.
fn tick_points(frame: &Frame) -> [Vec2; 3] {
    let down = element(frame, "tick short");
    let up = element(frame, "tick long");
    close(down.opacity, 1.0);
    close(up.opacity, 1.0);
    [down.corners[3], down.corners[1], up.corners[2]]
}

fn close_point(actual: Vec2, expected: Vec2) {
    close(actual.x, expected.x);
    close(actual.y, expected.y);
}

#[test]
fn a_checkbox_tick_is_drawn_short_stroke_first_and_erased_long_stroke_first() {
    use kit_ui::widgets::amethyst::checkbox;
    let mut layer = started(checkbox("Option", false));
    layer.show(Some(checkbox("Option", true)));
    layer.tick(10 * MS);
    layer.tick(35 * MS);
    let down = tick_points(&draw(&layer));
    layer.tick(110 * MS);
    let up = tick_points(&draw(&layer));
    layer.tick(160 * MS);
    let full = draw(&layer);
    let [start, bend, end] = tick_points(&full);
    assert!(start.x < bend.x && bend.x < end.x);
    assert!(end.y < start.y && start.y < bend.y);
    close_point(bend, element(&full, "tick long").corners[0]);

    // The first 50 ms draw the short leg. The next 100 ms draw the longer one.
    close_point(down[0], start);
    close_point(down[1], start.midpoint(bend));
    close_point(down[2], bend);
    close_point(up[1], bend);
    close_point(up[2], bend.midpoint(end));

    layer.show(Some(checkbox("Option", false)));
    layer.tick(210 * MS);
    layer.tick(260 * MS);
    let erasing = tick_points(&draw(&layer));
    close_point(erasing[1], bend);
    close_point(erasing[2], bend.midpoint(end));
    layer.tick(335 * MS);
    let erasing = tick_points(&draw(&layer));
    close_point(erasing[1], start.midpoint(bend));
    close_point(erasing[2], bend);
}

#[test]
fn a_selected_option_and_a_reduced_motion_checkbox_show_the_same_complete_tick() {
    use kit_ui::widgets::{
        MenuRow,
        amethyst::{checkbox, option},
    };
    let mut item = MenuRow::new("Loop");
    item.checked = true;
    let selected = draw(&started(option(&item)));
    let mut layer = started(checkbox("Option", false));
    layer.set_reduced_motion(true);
    layer.show(Some(checkbox("Option", true)));
    layer.tick(10 * MS);
    let checked = draw(&layer);
    let relative = |frame: &Frame| {
        let mark = element(frame, "mark").corners;
        let points = tick_points(frame);
        for point in points {
            assert!(point.cmpgt(mark[3]).all() && point.cmplt(mark[1]).all());
        }
        let bottom_left = Vec2::new(points[0].x, points[1].y);
        close_point(bottom_left.midpoint(points[2]), mark[3].midpoint(mark[1]));
        points.map(|point| point - mark[3])
    };
    for (a, b) in relative(&selected).into_iter().zip(relative(&checked)) {
        close_point(a, b);
    }
}
