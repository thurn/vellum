//! The rows of a centred fan too long for one row, with and without a left limit for its back
//! rows, and the gap a fan leaves between groups of items.

use glam::{Quat, Vec2};
use kit_space::arrange::{
    CentredFan, Container, Fan, Group, Limits, Placed, Policy, Region, Solved, arrange,
};
use kit_space::camera::Camera;

use super::arrange::{profiles, projected_face, rectangles, verify};

/// The phone's hand fan at 393 by 759, with `back_left` in points from the window's left edge.
fn hand(camera: &Camera, target: f32, back_left: Option<f32>) -> Container {
    let window = camera.window.size;
    let anchor = camera.screen_pose(Vec2::new(0.0, -0.62), 300.0, Quat::IDENTITY, 0.5);
    let units = anchor.scale * crate::card().y;
    Container {
        region: Region {
            centre: anchor.position,
            size: units * Vec2::new(2.0 * window.width / window.height, 0.55),
            rotation: anchor.rotation,
        },
        policy: Policy::Fan(Fan::Centred(CentredFan {
            height: f32::min(
                100.0 / (crate::card().x / crate::card().y),
                window.height * 0.28,
            ) / window.height,
            radius: 14.0,
            step: 0.95,
            span: 3.35,
            bias: 0.6_f32.to_radians(),
            inverted: false,
            depth_step: 1.5,
            back_left: back_left.map(|left| (left - window.width / 2.0) * 2.0 / window.height),
            slide_below: None,
            group_gap: 0.0,
        })),
        limits: Limits {
            press_points: target,
            overlap: true,
            scroll: true,
            ..Limits::default()
        },
    }
}

/// The visible items in rows, in the order of the items. A row runs left to right, so each
/// step left starts the next row.
fn rows<'a>(solved: &'a Solved, camera: &Camera) -> Vec<Vec<&'a Placed>> {
    let mut rows: Vec<Vec<&Placed>> = Vec::new();
    let mut last = f32::INFINITY;
    for placed in solved.items.iter().filter(|placed| placed.in_view) {
        let x = camera.to_screen(placed.pose.position).x;
        if x < last {
            rows.push(Vec::new());
        }
        rows.last_mut().unwrap().push(placed);
        last = x;
    }
    rows
}

#[test]
fn a_fans_back_rows_stay_right_of_its_left_limit() {
    let (camera, target) = profiles()[1];
    let size = Vec2::new(crate::card().x, crate::card().y);
    let limit = camera.window.size.width / 2.0 - 28.0;
    for count in [6, 7, 8, 9, 14] {
        let items = rectangles(count, size);
        let solved = arrange(&hand(&camera, target, Some(limit)), &items, &camera, 0);
        verify(&items, &solved, &camera, target);
        let rows = rows(&solved, &camera);
        assert!(rows.len() > 1, "{count} cards take more than one row");
        // The front row holds the first cards, and the rows behind it the newest.
        let front = camera.to_screen(rows[0][0].pose.position).y;
        assert!(
            rows[1..]
                .iter()
                .flatten()
                .all(|placed| camera.to_screen(placed.pose.position).y < front),
            "{count} cards: the first row is in front"
        );
        for placed in rows[1..].iter().flatten() {
            let face = projected_face(&items[0], placed, &camera);
            let left = face
                .iter()
                .fold(f32::INFINITY, |left, corner| left.min(corner.x));
            assert!(
                left >= limit - 0.01,
                "{count} cards: back row card {} reaches {left}, left of {limit}",
                placed.key
            );
        }
    }
}

#[test]
fn a_fan_without_a_limit_centres_every_row_on_its_anchor() {
    let (camera, target) = profiles()[1];
    let size = Vec2::new(crate::card().x, crate::card().y);
    let middle = camera.window.size.width / 2.0;
    for count in [6, 7, 8, 9] {
        let items = rectangles(count, size);
        let solved = arrange(&hand(&camera, target, None), &items, &camera, 0);
        verify(&items, &solved, &camera, target);
        let rows = rows(&solved, &camera);
        if count == 7 {
            assert_eq!(rows.iter().map(Vec::len).collect::<Vec<_>>(), [3, 4]);
        }
        for row in rows {
            let ends = [row[0], row[row.len() - 1]]
                .map(|placed| (camera.to_screen(placed.pose.position).x - middle).abs());
            assert!((ends[0] - ends[1]).abs() < 2.0, "{count} cards: {ends:?}");
        }
    }
}

/// The phone's fan with `group_gap`, and `count` cards whose last `away` are a group of their
/// own, as the cards a hand shows from other zones are.
fn grouped(
    camera: &Camera,
    target: f32,
    (count, away): (usize, usize),
    group_gap: f32,
) -> (Vec<kit_space::arrange::Item>, Solved) {
    let mut container = hand(camera, target, None);
    if let Policy::Fan(Fan::Centred(fan)) = &mut container.policy {
        fan.group_gap = group_gap;
    }
    let mut items = rectangles(count, Vec2::new(crate::card().x, crate::card().y));
    for (index, item) in items.iter_mut().enumerate() {
        item.group = Some(Group {
            key: u64::from(index + away >= count),
            identical: None,
        });
    }
    let solved = arrange(&container, &items, camera, 0);
    (items, solved)
}

#[test]
fn a_fan_leaves_a_gap_between_groups_that_costs_no_card_or_row() {
    for (camera, target) in profiles() {
        for count in 3..=10 {
            let (items, gapped) = grouped(&camera, target, (count, 2), 1.0);
            verify(&items, &gapped, &camera, target);
            let (_, plain) = grouped(&camera, target, (count, 2), 0.0);
            let shown = |solved: &Solved| solved.items.iter().filter(|p| p.in_view).count();
            assert_eq!(
                shown(&gapped),
                shown(&plain),
                "{count} cards: one is hidden"
            );
            let (gapped_rows, plain_rows) = (rows(&gapped, &camera), rows(&plain, &camera));
            assert_eq!(
                gapped_rows.len(),
                plain_rows.len(),
                "{count} cards: a row more"
            );
            if gapped_rows.len() == 1 {
                let x = |index: usize| camera.to_screen(gapped.items[index].pose.position).x;
                let (step, across) = (x(1) - x(0), x(count - 2) - x(count - 3));
                assert!(
                    across >= step,
                    "{count} cards: the gap {across} is under {step}"
                );
            }
        }
    }
    // A short hand on the phone has room for the whole gap.
    let (camera, target) = profiles()[1];
    let (_, gapped) = grouped(&camera, target, (3, 2), 1.0);
    let x = |index: usize| camera.to_screen(gapped.items[index].pose.position).x;
    let (across, step) = (x(1) - x(0), x(2) - x(1));
    assert!(
        across > 1.5 * step,
        "the gap {across} is not wider than {step}"
    );
}
