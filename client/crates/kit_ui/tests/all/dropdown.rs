//! An Amethyst dropdown's list appears at once when it opens, and fades back into its field as it
//! closes, unless motion is reduced.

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

/// Opens the list at 10 ms and returns where its first row was drawn in the next frame, with its
/// opacity, and where it rests.
fn open(layer: &mut Layer, above: f32) -> (f32, f32, f32) {
    layer.show(Some(screen(above, true)));
    layer.tick(10 * MS);
    layer.tick(11 * MS);
    let first = draw(layer);
    let opacity = row(&first).expect("the list is drawn").opacity;
    let at_first = top(&first);
    layer.tick(400 * MS);
    (at_first, opacity, top(&draw(layer)))
}

#[test]
fn a_list_appears_in_place_when_it_opens_and_fades_back_into_its_field() {
    for above in [40.0, 860.0] {
        let mut layer = started(above, false);
        let (first, opacity, rest) = open(&mut layer, above);
        assert!((opacity - 1.0).abs() < 1e-3, "opaque at once: {opacity}");
        assert!((first - rest).abs() < 1e-3, "in place: {first} then {rest}");

        layer.show(Some(screen(above, false)));
        layer.tick(410 * MS);
        layer.tick(460 * MS);
        let closing = draw(&layer);
        let leaving = row(&closing).expect("a closing list is drawn until its leave ends");
        assert!(leaving.opacity < 1.0 && leaving.opacity > 0.0);
        assert!(!leaving.interactive, "a closing list takes no presses");
        let toward = if above < 100.0 {
            leaving.corners[0].y <= rest
        } else {
            leaving.corners[0].y >= rest
        };
        assert!(toward, "it goes back toward the field");
        assert!(!layer.tick(700 * MS).moving);
        assert!(row(&draw(&layer)).is_none());
    }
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
