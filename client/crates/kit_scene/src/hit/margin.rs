//! The press margin: where a press just outside a card still reaches it, and the size of a
//! card's press area with that margin, which the "reachable" check measures.

use glam::Vec2;

use kit_frame::frame::{Frame, Resolved, Role};
use kit_ui::input::{Rect, Size};

use super::{
    CELL, Overlaps, bounds, catches_anywhere, hit_with_overlaps, intersection, is_within, redirect,
    visible_bounds,
};

/// How far outside a card, in logical points, a press still reaches it where nothing else
/// catches the press. Between two cards nearer than twice this, a press reaches the nearer
/// (`near_card`), so their margins split the gap. A card on a touch layout may be drawn shorter
/// than a finger's target, and its press area is then the card and this margin around it.
pub const PRESS_MARGIN: f32 = 3.0;

/// Whether a press at each of a grid of points across `rect`, just inside its edges, reaches
/// element `index` or one of its descendants.
fn reached_everywhere(frame: &Frame, index: u32, rect: Rect) -> bool {
    const STEPS: u8 = 8;
    let inset = 0.25;
    (0..=STEPS).all(|row| {
        (0..=STEPS).all(|column| {
            let point = Vec2::new(
                rect.x + inset + (rect.width - 2.0 * inset) * f32::from(column) / f32::from(STEPS),
                rect.y + inset + (rect.height - 2.0 * inset) * f32::from(row) / f32::from(STEPS),
            );
            frame
                .pick(point, catches_anywhere)
                .is_some_and(|at| is_within(frame, redirect(frame, point, at), index))
        })
    })
}

/// Whether a square `side` points wide fits over card `index` and its margin so that every press
/// in it reaches the card, though something else covers part of the card. [`press_area`] measures
/// no margin for such a card, but a press beside the uncovered part still reaches it
/// (`near_card`): a card 39.8 points wide under the edge of a stack item is pressed over 40.
/// Only a card too small for the hit test's grid to say so itself is tried, at each half point.
/// `overlaps` must have been built from `frame`.
#[must_use]
pub fn has_press_square(frame: &Frame, overlaps: &Overlaps, index: u32, side: f32) -> bool {
    /// How far apart, in logical points, the squares tried and the presses in each stand.
    const SHIFT: f32 = 0.5;
    const APART: f32 = 5.0;
    let element = &frame.resolved[index as usize];
    if element.role != Role::Card || !catches_anywhere(element) {
        return false;
    }
    let Some(rect) = visible_bounds(element) else {
        return false;
    };
    let spare = Vec2::new(rect.width, rect.height) + 2.0 * PRESS_MARGIN - side;
    if spare.min_element() < 0.0 || rect.width.min(rect.height) >= side + 2.0 * CELL {
        return false;
    }
    let steps = |length: f32, step: f32| (length / step).ceil() as u32;
    let across = steps(side, APART);
    let reaches = |corner: Vec2| {
        (0..=across).all(|row| {
            (0..=across).all(|column| {
                let point = corner + Vec2::new(column as f32, row as f32) * (side / across as f32);
                hit_with_overlaps(frame, overlaps, point)
                    .is_some_and(|at| is_within(frame, at, index))
            })
        })
    };
    (0..=steps(spare.x, SHIFT)).any(|right| {
        (0..=steps(spare.y, SHIFT)).any(|down| {
            let shift = (Vec2::new(right as f32, down as f32) * SHIFT).min(spare);
            reaches(Vec2::new(rect.x, rect.y) - PRESS_MARGIN + shift)
        })
    })
}

/// How much smaller, in logical points, a copy under a pile's top card may be drawn: it lies a
/// little further up the table, where perspective draws it smaller.
const COPY_SIZE: f32 = 1.0;

/// How far, in logical points, an edge may stand from another and still count as the same.
const EDGE: f32 = 0.05;

/// The card a press at `point` reaches through its margin when it reaches nothing itself: of
/// the cards that catch a press and that `accepts`, the one whose box in view (cut to its clip)
/// grown by `PRESS_MARGIN` holds `point` and lies nearest it, the topmost of equally near ones.
pub(super) fn near_card(
    frame: &Frame,
    point: Vec2,
    accepts: impl Fn(&Resolved) -> bool,
) -> Option<u32> {
    let mut best: Option<(f32, u32)> = None;
    for (index, element) in frame.resolved.iter().enumerate() {
        if element.role != Role::Card || !catches_anywhere(element) || !accepts(element) {
            continue;
        }
        let Some(rect) = visible_bounds(element) else {
            continue;
        };
        let dx = (rect.x - point.x)
            .max(point.x - rect.x - rect.width)
            .max(0.0);
        let dy = (rect.y - point.y)
            .max(point.y - rect.y - rect.height)
            .max(0.0);
        let distance = dx.max(dy);
        if distance > PRESS_MARGIN {
            continue;
        }
        let index = index as u32;
        let nearer = best.is_none_or(|(least, other)| {
            distance
                .total_cmp(&least)
                .then_with(|| frame.compare_paint(other, index))
                .is_lt()
        });
        if nearer {
            best = Some((distance, index));
        }
    }
    best.map(|(_, index)| index)
}

/// The size of card `index`'s press area with its margin: its box, when nothing that catches a
/// press overlaps it, grown on each side by `PRESS_MARGIN` or less where something else catches
/// a press nearer than that. A press between two cards reaches the nearer, so beside another
/// card the margin is half the gap between them; beside anything else, the gap; and on a side
/// where something drawn under the card reaches past it, none, unless it is a copy of the card
/// under it in a pile. `None` when it is no card, or
/// something other than its own descendants and ancestors may be drawn over its box.
/// `overlaps` must have been built from `frame`.
#[must_use]
pub fn press_area(frame: &Frame, overlaps: &Overlaps, index: u32) -> Option<Size> {
    let element = &frame.resolved[index as usize];
    if element.role != Role::Card || !catches_anywhere(element) {
        return None;
    }
    let rect = bounds(element);
    let grown = Rect {
        x: rect.x - PRESS_MARGIN,
        y: rect.y - PRESS_MARGIN,
        width: rect.width + 2.0 * PRESS_MARGIN,
        height: rect.height + 2.0 * PRESS_MARGIN,
    };
    // Left, right, top and bottom.
    let mut margins = [PRESS_MARGIN; 4];
    let mut covered_maybe = false;
    for other in overlaps.near(grown) {
        let near = &frame.resolved[other as usize];
        if other == index
            || is_within(frame, other, index)
            || is_within(frame, index, other)
            || !catches_anywhere(near)
        {
            continue;
        }
        let them = bounds(near);
        let across = them.y < rect.bottom() && them.bottom() > rect.y;
        let along = them.x < rect.right() && them.right() > rect.x;
        if intersection(rect, them).is_some() {
            // A copy under the top card of a pile shares the pile's input target with it, so a
            // press on the copy reaches the same permanent.
            let copy = near.role == Role::Card
                && !near.interactive
                && (them.width - rect.width).abs() < COPY_SIZE
                && (them.height - rect.height).abs() < COPY_SIZE;
            if copy {
                continue;
            }
            covered_maybe |= frame.may_paint_over(other, index);
            // Drawn under the card, it catches a press only where it reaches past the card's
            // edges, so the card keeps no margin on those sides.
            // A copy stacked straight up a pile shares the card's sides to within rounding.
            let past = [
                them.x < rect.x - EDGE,
                them.right() > rect.right() + EDGE,
                them.y < rect.y - EDGE,
                them.bottom() > rect.bottom() + EDGE,
            ];
            for (margin, past) in margins.iter_mut().zip(past) {
                if past {
                    *margin = 0.0;
                }
            }
            continue;
        }
        let share = if near.role == Role::Card { 0.5 } else { 1.0 };
        let gaps = [
            (across, rect.x - them.right()),
            (across, them.x - rect.right()),
            (along, rect.y - them.bottom()),
            (along, them.y - rect.bottom()),
        ];
        for (margin, (facing, gap)) in margins.iter_mut().zip(gaps) {
            if facing && gap >= 0.0 {
                *margin = margin.min(gap * share);
            }
        }
    }
    // Cards of one depth-tested band can cross, so paint order cannot say whether one drawn
    // near another covers it; presses across the card's box must reach it.
    if covered_maybe && !reached_everywhere(frame, index, rect) {
        return None;
    }
    let [left, right, top, bottom] = margins;
    Some(Size {
        width: rect.width + left + right,
        height: rect.height + top + bottom,
    })
}
