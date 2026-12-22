//! The focus targets of a flat screen: its controls in tree order, none for a covered control,
//! and only a sheet's controls while the sheet holds the focus.

use glam::Affine3A;
use kit_base::geometry::{Window, plane::ScreenPlane};
use kit_frame::frame::{Frame, FrameBuilder};
use kit_scene::hit::{Coverage, Overlaps, covered, covered_more_than, covering, hit, is_within};
use kit_scene::targets::{Group, Scope, Target, focus_targets, no_table};
use kit_ui::element::{Element, Position, column, row};
use kit_ui::input::Tier;
use kit_ui::layout::Layer;
use kit_ui::widgets::button;

/// The frame `layer` writes on its own in a 1440 by 900 point window.
fn write(layer: &mut Layer) -> Frame {
    let mut frame = Frame::with_capacity(64, 256, 4096);
    let mut builder = FrameBuilder::new(&mut frame, Tier::Baseline, crate::card());
    let (layout_nodes, text_runs) = layer.take_work();
    builder.layout_work(layout_nodes, text_runs);
    let plane = ScreenPlane::new(Affine3A::IDENTITY, Window::default(), 1.0, 1.0);
    layer.write(&mut builder, &plane, true);
    builder.finish();
    frame
}

fn pressable(name: &str) -> Element {
    button(name).name(name).on_press(name.to_owned())
}

/// The names of the targets, after checking that a press at each one's press point reaches it.
fn names(frame: &Frame, targets: &[Target]) -> Vec<String> {
    targets
        .iter()
        .map(|target| {
            let name = frame.name(frame.resolved[target.index as usize].name);
            let reached = hit(frame, target.press);
            assert!(
                reached.is_some_and(|at| is_within(frame, at, target.index)),
                "a press at the press point of {name} reaches {reached:?}"
            );
            name.to_owned()
        })
        .collect()
}

fn screen(sheet: Option<Element>) -> Element {
    column()
        .name("screen")
        .width(1440.0)
        .height(900.0)
        .child(pressable("one"))
        .child(
            row()
                .name("row")
                .child(pressable("two"))
                .child(pressable("three")),
        )
        .children(sheet)
}

#[test]
fn flat_controls_are_listed_in_tree_order() {
    let mut layer = Layer::new();
    layer.show(Some(screen(None)));
    let frame = write(&mut layer);
    let scope = Scope::of(&layer, true);
    assert_eq!(scope, Scope::Screen);
    let targets = focus_targets(&frame, scope, &no_table);
    assert_eq!(names(&frame, &targets), ["one", "two", "three"]);
    assert!(targets.iter().all(|target| target.group == Group::Edge));
}

#[test]
fn a_covered_control_has_no_target() {
    let mut layer = Layer::new();
    let panel = |name: &str| {
        row()
            .name(name)
            .position(Position::Absolute)
            .inset([Some(0.0), Some(0.0), Some(0.0), Some(0.0)])
            .background([40, 40, 40, 255])
    };
    let screen = column()
        .name("screen")
        .width(1440.0)
        .height(900.0)
        .child(
            row()
                .name("covered")
                .child(pressable("hidden"))
                .child(panel("first"))
                .child(panel("second")),
        )
        .child(pressable("shown"));
    layer.show(Some(screen));
    let frame = write(&mut layer);
    let targets = focus_targets(&frame, Scope::of(&layer, true), &no_table);
    assert_eq!(names(&frame, &targets), ["shown"]);

    // Both panels span many squares of the hit grid. Each should appear
    // only once in tree order, and neither covers the next control.
    let overlaps = Overlaps::new(&frame);
    let index = |name: &str| {
        frame
            .resolved
            .iter()
            .position(|element| frame.name(element.name) == name)
            .unwrap() as u32
    };
    assert_eq!(
        covering(&frame, &overlaps, index("hidden")),
        [index("first"), index("second")]
    );
    assert!(covering(&frame, &overlaps, index("shown")).is_empty());
}

#[test]
fn a_sheet_scope_lists_only_the_sheets_controls() {
    let mut layer = Layer::new();
    let sheet = column()
        .name("sheet")
        .holds_focus()
        .child(pressable("save"))
        .child(pressable("close"));
    layer.show(Some(screen(Some(sheet))));
    let frame = write(&mut layer);
    let scope = Scope::of(&layer, true);
    assert!(matches!(scope, Scope::Within(_)));
    let targets = focus_targets(&frame, scope, &no_table);
    assert_eq!(names(&frame, &targets), ["save", "close"]);
    assert!(targets.iter().all(|target| target.group == Group::Sheet));
    // The whole screen still lists every control.
    let all = focus_targets(&frame, Scope::Screen, &no_table);
    assert_eq!(
        names(&frame, &all),
        ["one", "two", "three", "save", "close"]
    );
}

/// A card on the table whose box starts at `x`, `y`, 96 by 134 points.
fn table_card(id: u32, x: f32, y: f32, depth: f32) -> kit_frame::frame::Resolved {
    use kit_frame::frame::{NameRef, Place, Resolved, Role};
    let (right, bottom) = (x + 96.0, y + 134.0);
    Resolved {
        id: kit_frame::frame::ElementId(id),
        parent: u32::MAX,
        role: Role::Card,
        name: NameRef::default(),
        place: Place::named("table"),
        pose: Some(kit_base::pose::Pose::default()),
        corners: [
            glam::Vec2::new(x, bottom),
            glam::Vec2::new(right, bottom),
            glam::Vec2::new(right, y),
            glam::Vec2::new(x, y),
        ],
        depth,
        opacity: 1.0,
        clip: None,
        interactive: true,
        state: kit_frame::frame::StateBits::default(),
        face: Some(1),
        count: 1,
        annotations: Default::default(),
    }
}

/// A row of eight cards, each overlapping the one before by most of its width, a ninth card
/// (the blocker) at `blocker_x` over the row's middle, and a painted panel of the flat layer over
/// the row's right end. The blocker covers the centre of the cards under it, so their press
/// points come from the cell grid rather than the first probe at their centre. With `lift`, the
/// first card is drawn raised 60 points above its resting place (`Frame::lifted`).
fn crowded_table(blocker_x: f32, lift: bool) -> Frame {
    use kit_frame::frame::{Lifted, NameRef, Place, Resolved, Role, StateBits};
    let mut frame = Frame::with_capacity(16, 0, 4096);
    let mut builder = FrameBuilder::new(&mut frame, Tier::Baseline, crate::card());
    for n in 0..8_u32 {
        builder.resolved(
            "row",
            table_card(n + 1, 100.0 + n as f32 * 30.0, 300.0, 10.0 + n as f32),
        );
    }
    builder.resolved("blocker", table_card(20, blocker_x, 330.0, 40.0));
    let panel = kit_base::geometry::Rect {
        x: 290.0,
        y: 280.0,
        width: 200.0,
        height: 200.0,
    };
    builder.resolved(
        "panel",
        Resolved {
            id: kit_frame::frame::ElementId(30),
            parent: u32::MAX,
            role: Role::Region,
            name: NameRef::default(),
            place: Place::Layer,
            pose: None,
            corners: [
                glam::Vec2::new(panel.x, panel.y),
                glam::Vec2::new(panel.right(), panel.y),
                glam::Vec2::new(panel.right(), panel.bottom()),
                glam::Vec2::new(panel.x, panel.bottom()),
            ],
            depth: 0.0,
            opacity: 1.0,
            clip: None,
            interactive: false,
            state: StateBits(StateBits::PAINTED),
            face: None,
            count: 1,
            annotations: Default::default(),
        },
    );
    builder.finish();
    if lift {
        let resting = frame.resolved[0].corners;
        for corner in &mut frame.resolved[0].corners {
            corner.y -= 60.0;
        }
        frame.lifted.push(Lifted {
            element: 0,
            corners: resting,
            depth: frame.resolved[0].depth,
            pose: frame.resolved[0].pose,
            raised: false,
        });
    }
    frame
}

fn check_coverage(frame: &Frame) {
    let mut reused = Coverage::new(frame);
    let indices = 0..frame.resolved.len() as u32;
    for index in indices.clone().chain(indices.rev()) {
        let fraction = covered(frame, index);
        for threshold in [fraction.next_down(), fraction, fraction.next_up(), 0.5] {
            let expected = fraction > threshold;
            assert_eq!(covered_more_than(frame, index, threshold), expected);
            assert_eq!(
                reused.covered_more_than(index, threshold),
                expected,
                "element {index}, coverage {fraction}, threshold {threshold}"
            );
        }
    }
}

#[test]
fn strict_coverage_matches_the_full_grid_at_adjacent_thresholds() {
    use kit_base::geometry::Rect;
    use kit_frame::frame::StateBits;

    for (x, lifted) in [(154.25, false), (203.75, true)] {
        let mut frame = crowded_table(x, lifted);
        check_coverage(&frame);
        // A transparent neighbour can still cut the grid across a sloping edge.
        frame.resolved[1].opacity = 0.0;
        frame.resolved[2].corners[0].x += 13.75;
        frame.resolved[2].clip = Some(Rect {
            x: 165.125,
            y: 310.25,
            width: 74.5,
            height: 102.75,
        });
        check_coverage(&frame);
        frame.resolved[3].state = StateBits(StateBits::SHOWN);
        check_coverage(&frame);

        // Even an element that catches no presses has zero coverage with no sampled area.
        frame.resolved[2].opacity = 0.0;
        frame.resolved[2].clip.as_mut().unwrap().width = 0.0;
        check_coverage(&frame);
    }
}

#[test]
fn a_clipped_panel_that_passes_presses_still_cuts_the_grid() {
    use glam::{Mat2, Vec2};
    use kit_base::geometry::Rect;
    use kit_frame::frame::StateBits;

    let mut frame = crowded_table(135.75, true);
    // The lifted card is in front of the row. Show the blocker above it so
    // that part of the rotated card is obscured.
    frame.resolved[8].state = StateBits(StateBits::SHOWN);
    let centre = Vec2::new(148.0, 307.0);
    for corner in &mut frame.resolved[0].corners {
        *corner = centre + Mat2::from_angle(0.31) * (*corner - centre);
    }
    let panel = &mut frame.resolved[9];
    panel.state = StateBits(StateBits::PASSES);
    panel.clip = Some(Rect {
        x: 300.0,
        y: 300.0,
        width: 20.0,
        height: 20.0,
    });
    let without_edge = covered(&frame, 0);
    // The clip stays outside the card. Moving only the left edge changes where
    // the grid samples the rotated card, even though the panel catches no press.
    for corner in [0, 3] {
        frame.resolved[9].corners[corner].x = 143.125;
    }
    assert!((covered(&frame, 0) - without_edge).abs() > f32::EPSILON);
    check_coverage(&frame);
}

#[test]
fn sparse_cards_share_the_work_of_finding_nearby_candidates() {
    const CARDS: u32 = 128;
    let mut frame = Frame::with_capacity(CARDS as usize, 0, 4096);
    let mut builder = FrameBuilder::new(&mut frame, Tier::Baseline, crate::card());
    for n in 0..CARDS {
        let x = (n % 16) as f32 * 120.0;
        let y = (n / 16) as f32 * 150.0;
        builder.resolved("card", table_card(n + 1, x, y, 1.0));
    }
    builder.finish();
    let mut coverage = Coverage::new(&frame);
    for index in 0..CARDS {
        assert_eq!(
            coverage.covered_more_than(index, 0.0),
            covered(&frame, index) > 0.0
        );
    }
    // Allow a full scan, one visit per card to cache its bounds and one
    // candidate per query after that.
    assert!(coverage.candidate_visits() <= (3 * CARDS) as usize);
}

fn on_table(element: &kit_frame::frame::Resolved) -> Option<kit_scene::targets::TableTarget> {
    (element.role == kit_frame::frame::Role::Card).then_some(kit_scene::targets::TableTarget {
        group: 0,
        shared: None,
    })
}

/// The cards a listing measures on the cell grid are listed with the same targets and press
/// points whether the listing's buffers are fresh or were used on an earlier frame in which the
/// same indices named cards in other places. Each press point reaches its card in the frame
/// the listing measured, and a card that something covers wholly has no target.
#[test]
fn reused_listings_match_fresh_ones_over_overlapping_lifted_and_covered_cards() {
    use kit_scene::hit::covered;
    use kit_scene::targets::{Listing, MOSTLY_COVERED, focus_targets_into};

    let cases = [
        (160.0, false),
        (220.0, false),
        (220.0, true),
        (100.0, true),
        (160.0, false),
        (130.0, false),
        (100.0, false),
    ];
    let mut reused = Listing::default();
    let mut cached = Listing::with_cache();
    let (mut targets, mut from_cache) = (Vec::new(), Vec::new());
    let mut measured_on_grid = 0;
    for (at, (blocker_x, lift)) in cases.into_iter().enumerate() {
        let frame = crowded_table(blocker_x, lift);
        focus_targets_into(&frame, Scope::Screen, &on_table, &mut targets, &mut reused);
        focus_targets_into(
            &frame,
            Scope::Screen,
            &on_table,
            &mut from_cache,
            &mut cached,
        );
        let fresh = focus_targets(&frame, Scope::Screen, &on_table);
        assert_eq!(targets, fresh, "frame {at}, reused buffers");
        assert_eq!(from_cache, fresh, "frame {at}, cached listing");
        let mut alone = Listing::default();
        focus_targets_into(
            &frame,
            Scope::Screen,
            &on_table,
            &mut Vec::new(),
            &mut alone,
        );
        assert_eq!(
            cached.resting_free_rects(&frame),
            alone.resting_free_rects(&frame),
            "frame {at}, free rectangles"
        );
        let mut resting = frame;
        resting.swap_lifted();
        for index in 0..resting.resolved.len() as u32 {
            let element = &resting.resolved[index as usize];
            if element.role != kit_frame::frame::Role::Card {
                continue;
            }
            let target = fresh.iter().find(|target| target.index == index);
            if covered(&resting, index) >= MOSTLY_COVERED {
                assert!(target.is_none(), "frame {at}: card {index} is covered");
                continue;
            }
            let Some(target) = target else { continue };
            let reached = hit(&resting, target.press);
            assert!(
                reached.is_some_and(|hit| is_within(&resting, hit, index)),
                "frame {at}: a press at card {index}'s point {} reaches {reached:?}",
                target.press
            );
            let rect = target.rect;
            let centre = rect.centre();
            measured_on_grid += usize::from(target.press != centre);
        }
    }
    assert!(
        measured_on_grid > 0,
        "some card is pressed away from its centre"
    );

    // Inside a modal sheet, no table card is listed, and the cards measured before leave the
    // sheet's listing as a fresh one makes it.
    let mut layer = Layer::new();
    let sheet = column()
        .name("sheet")
        .holds_focus()
        .child(pressable("close"));
    layer.show(Some(screen(Some(sheet))));
    let modal = write(&mut layer);
    let scope = Scope::of(&layer, true);
    focus_targets_into(&modal, scope, &on_table, &mut targets, &mut reused);
    assert_eq!(targets, focus_targets(&modal, scope, &on_table));
    assert_eq!(names(&modal, &targets), ["close"]);
}

/// When one card moves, a cached listing measures only that card again: the cards it does not
/// come near keep the press points measured in the frame before, which a fresh listing of the
/// new frame finds too, so the listing is the same with fewer points tested.
#[test]
fn a_cached_listing_measures_again_only_the_cards_near_a_change() {
    use kit_scene::targets::{Listing, focus_targets_into};

    let table = |mover_x: f32| {
        let mut frame = Frame::with_capacity(8, 0, 1024);
        let mut builder = FrameBuilder::new(&mut frame, Tier::Baseline, crate::card());
        for n in 0..3_u32 {
            builder.resolved("row", table_card(n + 1, n as f32 * 150.0, 100.0, 1.0));
        }
        builder.resolved("mover", table_card(9, mover_x, 100.0, 1.0));
        builder.finish();
        frame
    };
    let mut cached = Listing::with_cache();
    let mut targets = Vec::new();
    focus_targets_into(
        &table(600.0),
        Scope::Screen,
        &on_table,
        &mut targets,
        &mut cached,
    );
    cached.take_probes();
    let moved = table(650.0);
    focus_targets_into(&moved, Scope::Screen, &on_table, &mut targets, &mut cached);
    let mut fresh = Listing::default();
    let mut expected = Vec::new();
    focus_targets_into(&moved, Scope::Screen, &on_table, &mut expected, &mut fresh);
    assert_eq!(targets, expected);
    assert_eq!(targets.len(), 4);
    assert_eq!((cached.take_probes(), fresh.take_probes()), (1, 4));
}

/// A control whose centre is covered finds a press point on a coarse grid first (far fewer
/// probes than cutting a 200x260 pt box into 4x4 pt cells), and still falls back to the fine
/// grid when only a narrow strip remains uncovered.
#[test]
fn uncovered_point_prefers_coarse_grid_and_falls_back_for_narrow_strip() {
    use glam::Vec2;
    use kit_frame::frame::{ElementId, Place, Role};
    use kit_scene::targets::{Listing, focus_targets_into};

    let make = |blocker_w: f32| {
        let mut frame = Frame::with_capacity(4, 0, 1024);
        let mut builder = FrameBuilder::new(&mut frame, Tier::Baseline, crate::card());
        let mut target = table_card(1, 100.0, 100.0, 1.0);
        target.role = Role::Button;
        target.place = Place::Layer;
        target.pose = None;
        target.interactive = true;
        target.corners = [
            Vec2::new(100.0, 360.0),
            Vec2::new(300.0, 360.0),
            Vec2::new(300.0, 100.0),
            Vec2::new(100.0, 100.0),
        ];
        builder.resolved("target", target);
        let mut blocker = table_card(2, 100.0, 100.0, 0.5);
        blocker.place = Place::Layer;
        blocker.pose = None;
        blocker.interactive = true;
        blocker.corners = [
            Vec2::new(100.0, 360.0),
            Vec2::new(100.0 + blocker_w, 360.0),
            Vec2::new(100.0 + blocker_w, 100.0),
            Vec2::new(100.0, 100.0),
        ];
        builder.resolved("blocker", blocker);
        builder.finish();
        frame
    };

    let mut targets = Vec::new();
    let mut listing = Listing::default();
    focus_targets_into(
        &make(120.0),
        Scope::Screen,
        &on_table,
        &mut targets,
        &mut listing,
    );
    let coarse_probes = listing.take_probes();
    assert!(
        targets.iter().any(|t| t.id == ElementId(1)),
        "target should be reachable on the uncovered right half"
    );
    assert!(
        coarse_probes < 1_000,
        "coarse grid should find a press point without probing thousands of 4x4 cells (got {coarse_probes})"
    );

    focus_targets_into(
        &make(194.0),
        Scope::Screen,
        &on_table,
        &mut targets,
        &mut listing,
    );
    assert!(
        targets.iter().any(|t| t.id == ElementId(1)),
        "fine-grid fallback should still find a 6 pt uncovered strip"
    );
}
