//! Standalone flat-layer layout, clipping, scrolling and transitions.

use glam::{Affine3A, Vec2};
use kit_base::geometry::{Window, plane::ScreenPlane};
use kit_base::pose::Curve;
use kit_frame::frame::{ElementId, Frame, FrameBuilder, Role};
use kit_ui::element::{Anchor, Display, Element, Overflow, Position, Track, column, row, text};
use kit_ui::input::Tier;
use kit_ui::layout::Layer;

const MS: u64 = 1_000_000;
const SCALE: f32 = 2.0;

/// The frame `layer` writes on its own, with the layout work done since the last one.
fn write(layer: &mut Layer) -> Frame {
    write_in(layer, Tier::Baseline)
}

/// The frame `layer` writes on its own in `tier`.
fn write_in(layer: &mut Layer, tier: Tier) -> Frame {
    let mut frame = Frame::with_capacity(64, 256, 4096);
    let mut builder = FrameBuilder::new(&mut frame, tier, crate::card());
    let (layout_nodes, text_runs) = layer.take_work();
    builder.layout_work(layout_nodes, text_runs);
    let plane = ScreenPlane::new(Affine3A::IDENTITY, window(), 1.0, 1.0);
    layer.write(&mut builder, &plane, true);
    builder.finish();
    frame
}

/// A 1440 by 900 point window at two pixels per point.
fn window() -> Window {
    Window {
        scale: SCALE,
        ..Window::default()
    }
}

/// The resolved element of `role` named `name`: its id and its box as (left, top, width,
/// height).
fn find(frame: &Frame, role: Role, name: &str) -> (ElementId, [f32; 4]) {
    let element = (frame.resolved.iter())
        .find(|element| element.role == role && frame.name(element.name) == name)
        .unwrap_or_else(|| panic!("no {role:?} named {name:?} in the frame"));
    let min = element.corners.into_iter().reduce(Vec2::min).unwrap();
    let max = element.corners.into_iter().reduce(Vec2::max).unwrap();
    (element.id, [min.x, min.y, max.x - min.x, max.y - min.y])
}

fn close(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.01
}

fn region(name: &str) -> Element {
    row().name(name)
}

#[test]
fn swapped_siblings_keep_their_ids_and_lay_out_only_their_parent() {
    let mut layer = Layer::new();
    let screen = |first: &str, second: &str| {
        row()
            .name("screen")
            .child(text(first).padding(4.0))
            .child(text(second).padding(4.0))
    };
    layer.show(Some(screen("First", "Second")));
    let before = write(&mut layer);
    layer.show(Some(screen("Second", "First")));
    let after = write(&mut layer);

    for name in ["First", "Second"] {
        assert_eq!(
            find(&before, Role::Text, name).0,
            find(&after, Role::Text, name).0,
            "{name} keeps its id"
        );
    }
    assert!(
        find(&after, Role::Text, "Second").1[0] < find(&after, Role::Text, "First").1[0],
        "the two changed places"
    );
    // The window's root and the row whose children moved, and neither text.
    assert_eq!(after.work.layout_nodes, 2);
    assert_eq!(after.work.text_runs, 0);
}

#[test]
fn a_grid_track_of_points_leaves_the_rest_to_a_fraction() {
    let mut layer = Layer::new();
    layer.show(Some(
        region("grid")
            .display(Display::Grid)
            .grid_template_columns(vec![Track::Points(100.0), Track::Fraction(1.0)])
            .width(400.0)
            .height(50.0)
            .child(region("first"))
            .child(region("second")),
    ));
    let frame = write(&mut layer);
    let [grid_x, ..] = find(&frame, Role::Region, "grid").1;
    let [x, _, width, height] = find(&frame, Role::Region, "second").1;
    assert!(
        close(x - grid_x, 100.0),
        "the second column starts at {}",
        x - grid_x
    );
    assert!(close(width, 300.0), "the second column is {width} wide");
    assert!(close(height, 50.0), "a cell fills its row, not {height}");
}

#[test]
fn an_absolute_child_stands_at_its_insets() {
    let mut layer = Layer::new();
    layer.show(Some(
        region("parent").width(300.0).height(200.0).child(
            region("corner")
                .position(Position::Absolute)
                .inset([None, Some(10.0), Some(20.0), None])
                .width(50.0)
                .height(30.0),
        ),
    ));
    let frame = write(&mut layer);
    let [px, py, pw, ph] = find(&frame, Role::Region, "parent").1;
    let [x, y, width, height] = find(&frame, Role::Region, "corner").1;
    assert!(
        close(px + pw - (x + width), 10.0),
        "{} from the right",
        px + pw - x - width
    );
    assert!(
        close(py + ph - (y + height), 20.0),
        "{} from the bottom",
        py + ph - y - height
    );
}

#[test]
fn an_element_that_gains_an_anchor_stands_at_its_point() {
    let mut layer = Layer::new();
    let screen = |anchor: Option<Anchor>| {
        let mut badge = region("badge").width(40.0).height(20.0);
        badge.anchor = anchor;
        region("screen").padding(30.0).child(badge)
    };
    layer.show(Some(screen(None)));
    write(&mut layer);
    layer.show(Some(screen(Some(Anchor::Point(
        Vec2::new(200.0, 100.0),
        Vec2::new(0.5, 0.5),
    )))));
    let frame = write(&mut layer);
    let [x, y, width, height] = find(&frame, Role::Region, "badge").1;
    let want = [180.0, 90.0, 40.0, 20.0];
    assert!(
        [x, y, width, height]
            .iter()
            .zip(want)
            .all(|(&a, b)| close(a, b)),
        "the badge's box is {:?}",
        [x, y, width, height]
    );
}

/// A layer laid out in a 1440 by 900 window at two pixels to the point.
fn layer() -> Layer {
    let mut layer = Layer::new();
    layer.resize(window());
    layer
}

#[test]
fn a_native_field_follows_scroll_without_starting_text_entry_again() {
    use kit_ui::layout::EntryChange;
    use kit_ui::widgets::{FieldState, field};

    let mut layer = layer();
    layer.set_native_text_entry(|_| true);
    layer.set_font_scale(1.25);
    let input = field("notes", &FieldState::default());
    let size = input.style.text.size * 1.25;
    layer.show(Some(
        column()
            .name("box")
            .overflow(Overflow::Scroll)
            .height(200.0)
            .child(region("above").height(80.0).shrink(0.0))
            .child(input)
            .child(region("below").height(400.0).shrink(0.0)),
    ));
    let scroller = find(&write(&mut layer), Role::Region, "box").0;
    layer.focus_field("notes");
    let Some(EntryChange::Begin { entry, .. }) = layer.take_entry_change() else {
        panic!("the empty field starts text entry");
    };
    assert!(close(entry.font_size, size));
    assert!(layer.take_entry_change().is_none());
    assert!(layer.scroll(scroller, Vec2::new(0.0, 40.0)));
    let Some(EntryChange::Update(moved)) = layer.take_entry_change() else {
        panic!("scrolling moves the host control");
    };
    assert_eq!(moved.field, entry.field);
    assert!(close(entry.rect.y - moved.rect.y, 40.0));
    assert!(layer.take_entry_change().is_none());
}

#[test]
fn scrolling_moves_the_rows_without_layout_and_only_the_visible_ones_take_presses() {
    let mut layer = layer();
    let rows = (0..30).map(|index| text(&format!("Row {index}")).on_press(1_u8));
    layer.show(Some(
        column()
            .name("box")
            .overflow(Overflow::Scroll)
            .height(200.0)
            .children(rows),
    ));
    let before = write(&mut layer);
    let [x, y, ..] = find(&before, Role::Region, "box").1;
    let scroller = (layer.scroller_at(Vec2::new(x + 5.0, y + 5.0), true)).expect("the box scrolls");
    assert!(layer.scroll(scroller, Vec2::new(0.0, 300.0)));
    let after = write(&mut layer);

    assert_eq!((after.work.layout_nodes, after.work.text_runs), (0, 0));
    let top = |frame: &Frame, row: usize| find(frame, Role::Text, &format!("Row {row}")).1[1];
    for row in [0, 15, 29] {
        assert!(
            close(top(&before, row) - top(&after, row), 300.0),
            "row {row} moved by 300"
        );
    }
    for element in after.resolved.iter().filter(|e| e.role == Role::Text) {
        let (low, high) = (element.corners[2].y, element.corners[0].y);
        let shown = high > y && low < y + 200.0;
        assert_eq!(element.interactive, shown, "{}", after.name(element.name));
        assert!(element.clip.is_some());
    }
    // The wheel cannot scroll past the last row.
    assert!(layer.scroll(scroller, Vec2::new(0.0, 10_000.0)));
    assert!(!layer.scroll(scroller, Vec2::new(0.0, 10.0)));
}

#[test]
fn nested_clips_clip_to_their_intersection() {
    let mut layer = layer();
    layer.show(Some(
        region("outer")
            .overflow(Overflow::Clip)
            .width(200.0)
            .height(100.0)
            .child(
                region("inner")
                    .overflow(Overflow::Clip)
                    .margin([50.0, 0.0, 0.0, 150.0])
                    .width(100.0)
                    .height(100.0)
                    .shrink(0.0)
                    .child(text("Clipped")),
            ),
    ));
    let frame = write(&mut layer);
    let [ox, oy, ..] = find(&frame, Role::Region, "outer").1;
    let cut = frame.resolved[find_index(&frame, "Clipped")]
        .clip
        .expect("the text is clipped");
    let want = [ox + 150.0, oy + 50.0, 50.0, 50.0];
    assert!(
        [cut.x, cut.y, cut.width, cut.height]
            .iter()
            .zip(want)
            .all(|(&a, b)| close(a, b)),
        "{cut:?}"
    );
    // The frame's clips are in physical pixels.
    let inner = frame.clips[2];
    assert!(
        close(inner.x, 2.0 * want[0]) && close(inner.width, 100.0),
        "{inner:?}"
    );
}

/// The index in `frame.resolved` of the element named `name`.
fn find_index(frame: &Frame, name: &str) -> usize {
    (frame.resolved.iter())
        .position(|element| frame.name(element.name) == name)
        .unwrap_or_else(|| panic!("no element named {name:?}"))
}

#[test]
fn a_fading_node_is_partway_through_its_transition() {
    let mut layer = layer();
    let screen = |opacity: f32| {
        kit_ui::widgets::screen::with_transitions(
            region("screen").child(text("Fading").opacity(opacity)),
            400.0,
        )
    };
    layer.show(Some(screen(1.0)));
    layer.tick(0);
    assert!(!layer.tick(1_000 * MS).moving, "the fade in has ended");
    layer.show(Some(screen(0.0)));
    let begun = layer.tick(2_000 * MS);
    assert!(begun.moving, "the fade out begins at the next frame");
    assert!(begun.began, "the frame that begins it says so");
    let half = 2_000 * MS + 200 * MS;
    let halfway = layer.tick(half);
    assert!(halfway.moving && !halfway.began);
    let frame = write(&mut layer);
    let opacity = frame.resolved[find_index(&frame, "Fading")].opacity;
    let want = 1.0 - Curve::EASE_OUT.ease(0.5);
    assert!(close(opacity, want), "{opacity} halfway, not {want}");
    assert!(!layer.tick(2_000 * MS + 400 * MS).moving);
    let frame = write(&mut layer);
    assert!(close(
        frame.resolved[find_index(&frame, "Fading")].opacity,
        0.0
    ));
}

#[test]
fn a_screen_built_again_before_its_first_frame_glides_nothing() {
    // The start screen is built before the host's agents arrive and again with them, both
    // before any frame draws it. The rows push the title above them to a new place, but no
    // frame ever drew the title at its old one, so it must not glide there. A screen shown
    // before the first frame stands whole from that frame, as the web's first page does, so
    // nothing moves at all.
    let mut layer = layer();
    let screen = |rows: usize| {
        let rows = (0..rows).map(|at| region(&format!("row {at}")).width(100.0).height(50.0));
        column()
            .name("screen")
            .width(200.0)
            .child(text("Title"))
            .child(column().name("rows").children(rows))
    };
    layer.show(Some(screen(0)));
    layer.show(Some(screen(2)));
    layer.tick(0);
    assert!(
        !layer.tick(10 * MS).moving,
        "the first screen is not fading in"
    );
    let (_, first) = find(&write(&mut layer), Role::Text, "Title");
    layer.tick(1_000 * MS);
    let (_, rest) = find(&write(&mut layer), Role::Text, "Title");
    assert!(
        close(first[1], rest[1]),
        "the title stands at {first:?} on the first frames, not where it rests, {rest:?}"
    );
}

/// A scrolling column of `count` rows named "Row 0" on, 200 points tall.
fn rows_box(count: usize) -> Element {
    let rows = (0..count).map(|index| text(&format!("Row {index}")).on_press(1_u8));
    column()
        .name("box")
        .overflow(Overflow::Scroll)
        .height(200.0)
        .children(rows)
}

#[test]
fn a_list_that_loses_rows_scrolls_back_to_its_new_end() {
    let mut layer = layer();
    layer.show(Some(rows_box(30)));
    let frame = write(&mut layer);
    let [x, y, ..] = find(&frame, Role::Region, "box").1;
    let scroller = (layer.scroller_at(Vec2::new(x + 5.0, y + 5.0), true)).expect("the box scrolls");
    layer.scroll(scroller, Vec2::new(0.0, 10_000.0));

    // Ten rows still pass the box, by less than the thirty did: the last row now ends at the
    // box's bottom, with no gap after it.
    layer.show(Some(rows_box(10)));
    let frame = write(&mut layer);
    let last = find(&frame, Role::Text, "Row 9").1;
    assert!(
        close(last[1] + last[3], y + 200.0),
        "{last:?} in a box at {y}"
    );
    // With every row inside the box, nothing is scrolled off its top.
    layer.show(Some(rows_box(2)));
    let frame = write(&mut layer);
    assert!(close(find(&frame, Role::Text, "Row 0").1[1], y));
}

#[test]
fn an_anchored_element_in_a_scrolling_list_is_drawn_and_pressed_outside_it() {
    let mut layer = layer();
    let mut beside = text("Beside").on_press(1_u8);
    beside.anchor = Some(Anchor::Point(Vec2::new(900.0, 100.0), Vec2::ZERO));
    layer.show(Some(rows_box(30).child(beside)));
    let frame = write(&mut layer);
    let element = &frame.resolved[find_index(&frame, "Beside")];
    assert!(element.clip.is_none(), "{:?}", element.clip);
    assert!(element.interactive);
    let (id, ..) = layer
        .press_at(Vec2::new(905.0, 105.0), true)
        .expect("the anchored element takes the press");
    assert_eq!(id, element.id);
}

#[test]
fn a_child_overflowing_a_box_that_does_not_clip_takes_presses_where_it_is_drawn() {
    let mut layer = layer();
    layer.show(Some(
        region("narrow").width(20.0).height(20.0).child(
            text("Wide")
                .on_press(1_u8)
                .margin([0.0, 0.0, 0.0, 60.0])
                .shrink(0.0),
        ),
    ));
    let frame = write(&mut layer);
    let (id, [x, y, width, height]) = find(&frame, Role::Text, "Wide");
    assert!(frame.resolved[find_index(&frame, "Wide")].interactive);
    let centre = Vec2::new(x + width / 2.0, y + height / 2.0);
    let (pressed, ..) = layer.press_at(centre, true).expect("the press reaches it");
    assert_eq!(pressed, id);
}

// The generic checks catch overlap and small touch targets, but an oversized
// desktop button can pass both. Measure the three faces after layout.
#[test]
fn amethyst_buttons_grow_from_the_same_minimum_with_larger_or_wrapped_text() {
    use kit_ui::widgets::amethyst::Card;

    for (compact, minimum) in [(false, 36.0), (true, 40.0)] {
        let card = Card::fit(window(), compact);
        let mut layer = layer();
        let long = "An action that needs several lines";
        let answer = "A long answer that needs more than the entire width of a menu card";
        layer.show(Some(
            column()
                .width(180.0)
                .child(card.action("Play"))
                .child(card.button("Back"))
                .child(card.primary_button("Start"))
                .child(card.action(long))
                .child(card.button(answer)),
        ));
        let normal = write(&mut layer);
        layer.set_font_scale(1.5);
        let large = write(&mut layer);
        for name in ["Play", "Back", "Start"] {
            assert!(close(find(&normal, Role::Button, name).1[3], minimum));
            assert!(find(&large, Role::Button, name).1[3] > minimum);
        }
        let [_, _, width, height] = find(&normal, Role::Button, answer).1;
        assert!(width < card.width && height > minimum);
        assert!(find(&normal, Role::Button, long).1[3] > minimum);
        assert!(find(&large, Role::Button, long).1[3] > find(&normal, Role::Button, long).1[3]);
    }
}

#[test]
fn scrolling_the_card_keeps_the_heading_and_footer_in_place() {
    use kit_ui::widgets::amethyst::{BODY, Card};

    let card = Card::fit(window(), false);
    let mut layer = layer();
    let rows = column().children((0..20).map(|n| card.action(&format!("Item {n}"))));
    layer.show(Some(card.assemble(
        region("title").height(60.0),
        rows,
        // `assemble` names the footer it is given, so a button is wrapped to keep its own name.
        Some(row().child(card.action("Done"))),
    )));
    let before = write(&mut layer);
    let (body, [_, top, _, height]) = find(&before, Role::Region, BODY);
    assert!(layer.scroll(body, Vec2::new(0.0, 10_000.0)));
    let after = write(&mut layer);
    for (role, name) in [(Role::Region, "title"), (Role::Button, "Done")] {
        assert_eq!(find(&before, role, name), find(&after, role, name));
    }
    let [_, last, _, h] = find(&after, Role::Button, "Item 19").1;
    assert!(last >= top && close(last + h, top + height));
}

#[test]
fn a_clipped_menu_button_keeps_one_stationary_target_during_a_press() {
    use kit_base::paint::MenuSurface;
    use kit_frame::frame::StateBits;
    use kit_ui::widgets::amethyst::Card;

    let card = Card::fit(window(), false);
    let mut layer = layer();
    layer.show(Some(
        column()
            .width(240.0)
            .height(30.0)
            .overflow(Overflow::ScrollY)
            .child(card.action("Select").on_press(1_u8)),
    ));
    let before = write(&mut layer);
    let (id, bounds) = find(&before, Role::Button, "Select");
    layer.point_at(Some(id), Some(id));
    let held = write(&mut layer);
    assert_eq!(find(&held, Role::Button, "Select"), (id, bounds));
    let [face] = held.menu_faces.as_slice() else {
        panic!("expected one material for the button");
    };
    assert_eq!(face.material, MenuSurface::Button);
    assert_eq!(face.id, id);
    assert!(close(face.scale, SCALE));
    assert!(face.state.has(StateBits::HELD));
    let pressed: Vec<_> = held
        .resolved
        .iter()
        .filter(|node| node.interactive)
        .collect();
    assert_eq!(pressed.len(), 1);
    assert_eq!(pressed[0].id, id);
    assert_eq!(face.clip, pressed[0].clip);
    let clip = face.clip.expect("scroll clip");
    assert!(face.rect.height > clip.height);
    assert_eq!(
        layer
            .press_at(Vec2::new(clip.x + 1.0, clip.y + 1.0), true)
            .unwrap()
            .0,
        id
    );
    assert!(
        layer
            .press_at(Vec2::new(clip.x + 1.0, clip.bottom() + 1.0), true)
            .is_none()
    );
}

/// A HUD button floats over the table with no menu card. Only the Enhanced renderer lights it, so
/// only an Enhanced frame records its face, marked bare; a Baseline frame draws the same records
/// and holds no face, so it needs no menu pipeline.
#[test]
fn a_table_surface_has_a_bare_face_only_in_enhanced() {
    use kit_base::paint::MenuSurface;
    use kit_ui::widgets::button;

    let hud_button = || column().child(button("Pass").on_press(1_u8));
    let mut enhanced = layer();
    enhanced.show(Some(hud_button()));
    let lit = write_in(&mut enhanced, Tier::Enhanced);
    let mut baseline = layer();
    baseline.show(Some(hud_button()));
    let flat = write_in(&mut baseline, Tier::Baseline);

    let [face] = lit.menu_faces.as_slice() else {
        panic!(
            "expected one bare face in Enhanced, found {:?}",
            lit.menu_faces
        );
    };
    assert!(face.bare);
    assert_eq!(face.material, MenuSurface::Button);
    assert!(!face.paint.is_empty());
    assert!(flat.menu_faces.is_empty());
    assert_eq!(flat.draws, lit.draws);
}

#[test]
fn menu_and_in_game_buttons_share_unified_face_border_shadow_and_radius() {
    use kit_base::paint::MenuSurface;
    use kit_base::tokens::size;
    use kit_ui::element::Border;
    use kit_ui::widgets::amethyst::{Card, preferences};
    use kit_ui::widgets::button::{ButtonSize, ButtonStyle, ButtonTone, ButtonWidth};
    use kit_ui::widgets::{button, button_styled, icons, primary};

    let card = Card::fit(window(), false);
    let in_game_secondary = button("Pass");
    assert!(in_game_secondary.style.table);
    assert_eq!(in_game_secondary.style.surface, Some(MenuSurface::Button));
    assert!(close(
        in_game_secondary.style.radius,
        size::AMETHYST_FIELD_RADIUS
    ));

    for menu_secondary in [
        card.action("Play"),
        card.button("Back"),
        card.marked_button(icons::LINK, "Copy"),
    ] {
        assert!(!menu_secondary.primary);
        assert!(!menu_secondary.style.table);
        assert_eq!(menu_secondary.style.surface, Some(MenuSurface::Button));
        assert_eq!(
            menu_secondary.style.background,
            in_game_secondary.style.background
        );
        assert_eq!(
            menu_secondary.style.background_image,
            in_game_secondary.style.background_image
        );
        assert_eq!(menu_secondary.style.border, in_game_secondary.style.border);
        assert_eq!(
            menu_secondary.style.box_shadow,
            in_game_secondary.style.box_shadow
        );
        assert!(close(
            menu_secondary.style.radius,
            in_game_secondary.style.radius
        ));
    }

    let in_game_primary = primary("Keep");
    let menu_primary = card.primary_button("Start");
    assert!(in_game_primary.primary && menu_primary.primary);
    assert!(in_game_primary.style.table && !menu_primary.style.table);
    assert_eq!(menu_primary.style.surface, Some(MenuSurface::Button));
    assert_eq!(
        menu_primary.style.background,
        in_game_primary.style.background
    );
    assert_eq!(
        menu_primary.style.background_image,
        in_game_primary.style.background_image
    );
    assert_eq!(menu_primary.style.border, in_game_primary.style.border);
    assert_eq!(
        menu_primary.style.box_shadow,
        in_game_primary.style.box_shadow
    );
    assert!(close(
        menu_primary.style.radius,
        in_game_primary.style.radius
    ));

    let ghost_styled = button_styled(
        "Reset",
        ButtonStyle {
            tone: ButtonTone::Ghost,
            size: ButtonSize::Compact,
            width: ButtonWidth::Intrinsic,
        },
    )
    .surface(MenuSurface::Button);
    for ghost in [
        ghost_styled,
        card.text_action(icons::PLUS, "Add seat"),
        preferences::group("Audio", false),
    ] {
        assert!(!ghost.primary);
        assert!(!ghost.style.table);
        assert_eq!(ghost.style.surface, Some(MenuSurface::Button));
        assert_eq!(ghost.style.background, Some([0; 4]));
        assert!(ghost.style.background_image.is_empty());
        assert_eq!(ghost.style.border, Some(Border::uniform([0; 4], 0.0)));
        assert!(ghost.style.box_shadow.is_empty());
        assert!(close(ghost.style.radius, size::AMETHYST_FIELD_RADIUS));
    }
}

#[test]
fn icon_button_field_list_and_slider_variants_are_unified() {
    use kit_base::paint::MenuSurface;
    use kit_base::tokens::{color, shadow, size, type_style};
    use kit_ui::element::{Border, Overflow};
    use kit_ui::widgets::amethyst::{self, Card};
    use kit_ui::widgets::{
        FieldState, IconButtonStyle, ListOptions, field, icon_button, icon_button_styled, icons,
        level_at, list, list_with,
    };

    // Icon button variants: table disc, card disc, rimmed header, bare annotation.
    let table = icon_button(icons::GEAR, "Settings");
    assert!(table.style.table);
    assert_eq!(table.style.surface, Some(MenuSurface::Button));
    assert_eq!(table.style.background, Some(color::ICON_BUTTON));

    let card_disc = amethyst::icon(icons::EXIT, "Exit");
    let card_styled = icon_button_styled(icons::EXIT, "Exit", IconButtonStyle::Card);
    assert!(!card_disc.style.table);
    assert_eq!(card_disc.style.surface, card_styled.style.surface);
    assert_eq!(card_disc.style.background, Some(color::AMETHYST_FIELD));
    assert_eq!(card_disc.style.box_shadow, shadow::AMETHYST_FACE.to_vec());
    assert_eq!(card_disc.style.color, Some(color::AMETHYST_HEADING));

    let header = Card::header_button(icons::CLOSE, "Close");
    assert!(!header.style.table);
    assert_eq!(header.style.surface, None);
    assert!(header.style.box_shadow.is_empty());
    assert_eq!(header.style.background, Some([0; 4]));
    assert_eq!(header.children.len(), 1);

    let bare = icon_button_styled(icons::INFO, "Info", IconButtonStyle::Bare);
    assert_eq!(bare.style.width, Some(size::AMETHYST_TARGET));
    assert_eq!(bare.style.height, Some(size::AMETHYST_TARGET));
    assert_eq!(bare.style.background, Some([0; 4]));
    assert!(bare.shows.is_some());

    // Unified field styling: widgets::field has the Amethyst field look by default.
    let state = FieldState {
        text: "hello".to_owned(),
        ..FieldState::default()
    };
    let unified = field("search", &state);
    let wrapped = amethyst::text_field("search", &state);
    assert_eq!(unified.style.surface, Some(MenuSurface::Field));
    assert!(close(unified.style.radius, size::AMETHYST_FIELD_RADIUS));
    assert_eq!(unified.style.background, Some(color::AMETHYST_FIELD));
    assert_eq!(
        unified.style.border,
        Some(Border::uniform(
            color::AMETHYST_SILVER,
            size::AMETHYST_HAIRLINE
        ))
    );
    assert_eq!(unified.style.color, Some(color::AMETHYST_TEXT));
    assert_eq!(unified.style.text, type_style::AMETHYST_VALUE);
    assert_eq!(wrapped.style.surface, unified.style.surface);
    assert_eq!(wrapped.style.background, unified.style.background);
    assert_eq!(wrapped.style.border, unified.style.border);
    assert_eq!(wrapped.style.color, unified.style.color);

    // Unified list constructor: explicit scroll and focus options.
    let scrollable = list("log", []);
    assert_eq!(scrollable.style.overflow, Overflow::Scroll);
    assert!(scrollable.focus);
    let inline = list_with("options", [], ListOptions::INLINE);
    assert_eq!(inline.style.overflow, Overflow::Visible);
    assert!(!inline.focus);

    // Unified slider level_at uses the 20 pt thumb size.
    assert!(close(size::SLIDER_THUMB, 20.0));
    assert_eq!(level_at(10.0, 0.0, 220.0), 0);
    assert_eq!(level_at(110.0, 0.0, 220.0), 50);
    assert_eq!(level_at(210.0, 0.0, 220.0), 100);
}
