//! An Amethyst dropdown's list slides out of its field and fades in as it opens, and fades back
//! into the field as it closes, unless motion is reduced.

use glam::Affine3A;
use kit_base::geometry::{Window, plane::ScreenPlane};
use kit_frame::frame::{Frame, FrameBuilder, Resolved};
use kit_ui::element::{Action, Element, column};
use kit_ui::input::Tier;
use kit_ui::layout::Layer;
use kit_ui::widgets::MenuRow;
use kit_ui::widgets::amethyst::Card;
use kit_ui::widgets::screen::whole_window;

const MS: u64 = 1_000_000;

fn draw(layer: &Layer) -> Frame {
    let mut frame = Frame::with_capacity(64, 512, 512);
    frame.looking = true;
    let mut builder = FrameBuilder::new(&mut frame, Tier::Baseline, crate::card());
    let camera = ScreenPlane::new(Affine3A::IDENTITY, Window::default(), 1.0, 1.0);
    layer.write(&mut builder, &camera, true);
    builder.finish();
    frame
}

/// The first row of the list as drawn, if it is drawn.
fn row(frame: &Frame) -> Option<&Resolved> {
    (frame.resolved.iter()).find(|element| frame.name(element.name) == "Alpha")
}

fn top(frame: &Frame) -> f32 {
    row(frame).expect("the list is drawn").corners[0].y
}

/// A screen with one dropdown whose field stands `above` points from the window's top.
fn screen(above: f32, open: bool) -> Element {
    let rows: Vec<MenuRow> = ["Alpha", "Beta", "Gamma"]
        .into_iter()
        .map(|label| MenuRow {
            label: label.to_owned(),
            key: None,
            checked: false,
            enabled: true,
            action: Some(Action::new(label.to_owned())),
            submenu: Vec::new(),
        })
        .collect();
    let card = Card::fit(Window::default(), false);
    let field = card.dropdown(
        "Deck",
        "Chosen",
        open.then_some(&rows[..]),
        Action::new(0_u32),
    );
    let mut screen = column().name("Screen").child(field);
    screen.style.padding = [above, 0.0, 0.0, 0.0];
    whole_window(Window::default().size, screen)
}

fn started(above: f32, reduced: bool) -> Layer {
    let mut layer = Layer::new();
    layer.resize(Window::default());
    layer.set_reduced_motion(reduced);
    layer.show(Some(screen(above, false)));
    layer.tick(0);
    layer.tick(MS);
    layer
}

/// Opens the list at 10 ms and returns where its first row was drawn at 60 ms, with its
/// opacity, and where it rests.
fn open(layer: &mut Layer, above: f32) -> (f32, f32, f32) {
    layer.show(Some(screen(above, true)));
    layer.tick(10 * MS);
    layer.tick(60 * MS);
    let moving = draw(layer);
    let opacity = row(&moving).expect("the list is drawn").opacity;
    let during = top(&moving);
    layer.tick(400 * MS);
    (during, opacity, top(&draw(layer)))
}

#[test]
fn a_list_below_its_field_slides_down_out_of_it_and_fades_back_into_it() {
    let mut layer = started(40.0, false);
    let (during, opacity, rest) = open(&mut layer, 40.0);
    assert!(opacity > 0.0 && opacity < 1.0, "half faded in: {opacity}");
    assert!(
        during < rest,
        "it comes down from the field: {during} then {rest}"
    );
    assert!(rest - during < 6.0, "by less than the gap to the field");

    layer.show(Some(screen(40.0, false)));
    layer.tick(410 * MS);
    layer.tick(460 * MS);
    let closing = draw(&layer);
    let leaving = row(&closing).expect("a closing list is drawn until its leave ends");
    assert!(leaving.opacity < 1.0 && leaving.opacity > 0.0);
    assert!(!leaving.interactive, "a closing list takes no presses");
    assert!(
        leaving.corners[0].y <= rest,
        "it goes back up toward the field"
    );
    assert!(!layer.tick(700 * MS).moving);
    assert!(row(&draw(&layer)).is_none());
}

#[test]
fn a_list_above_its_field_slides_up_out_of_it() {
    let mut layer = started(860.0, false);
    let (during, _, rest) = open(&mut layer, 860.0);
    assert!(
        during > rest,
        "it rises from the field: {during} then {rest}"
    );
}

#[test]
fn with_reduced_motion_the_list_appears_and_goes_at_once() {
    let mut layer = started(40.0, true);
    layer.show(Some(screen(40.0, true)));
    layer.tick(10 * MS);
    let shown = draw(&layer);
    assert!((row(&shown).expect("the list is drawn").opacity - 1.0).abs() < 1e-3);
    let at_once = top(&shown);
    layer.tick(400 * MS);
    assert!((top(&draw(&layer)) - at_once).abs() < 1e-3);

    layer.show(Some(screen(40.0, false)));
    layer.tick(410 * MS);
    assert!(row(&draw(&layer)).is_none());
}
