//! Room for the phone's prompt pill beside the cards, on a table where no line across the
//! screen is clear of them. A large card on the stack closes most such lines, and the pill must
//! not cover it, because its text says what the prompt is about.

use kit_base::geometry::Rect;
use kit_base::tokens::type_style;

use super::PromptSlots;
use super::pill::words_height;
use crate::hud::placement_scene::{Group, PlacementScene, rect};

/// The most lines of a question that a pill is laid out on, in the order tried.
pub(super) const LINES: [usize; 2] = [5, 8];

/// Where the prompt bar's controls stand when the pill is placed.
pub(super) struct Controls {
    /// The height that the controls in the strip begin under.
    pub(super) over: f32,
    /// Where the dock's buttons begin, or the dock's right end when it holds none.
    pub(super) dock_left: f32,
    /// How far the controls in the middle band reach in from its left and right ends.
    pub(super) left: f32,
    pub(super) right: f32,
}

/// A free box near the middle band that holds `words`, a question and the line under it with its
/// size, on as many lines as they take there at `font_scale`, up to `most_lines`. Where the rows leave no such box, the pill may cover
/// permanents, whose faces a player can open, but never the cards on the stack.
pub(super) fn place(
    scene: &PlacementScene,
    slots: &PromptSlots,
    controls: &Controls,
    words: (&str, Option<(&str, f32)>),
    (min_width, font_scale): (f32, f32),
    most_lines: usize,
) -> Option<Rect> {
    let band = slots.middle;
    let gap = slots.metrics.asked_gap;
    let grown = |bounds: Rect, by: f32| {
        rect(
            bounds.x - by,
            bounds.y - by,
            bounds.width + 2.0 * by,
            bounds.height + 2.0 * by,
        )
    };
    let mut fixed: Vec<Rect> = [Group::Stack, Group::Piles]
        .into_iter()
        .flat_map(|group| scene.group(group))
        .chain(scene.controls())
        .chain(slots.phase_corner)
        .map(|bounds| grown(bounds, gap))
        .collect();
    let ends = [
        rect(slots.bar.x, band.y, controls.left, band.height),
        rect(
            slots.bar.right() - controls.right,
            band.y,
            controls.right,
            band.height,
        ),
    ];
    fixed.extend(
        ends.into_iter()
            .filter(|end| end.width > 0.0)
            .map(|end| grown(end, gap)),
    );
    // The pill's padding holds no words, so its edge may reach a little way over a permanent's.
    let rows = [Group::YourRows, Group::TheirRows]
        .into_iter()
        .flat_map(|group| scene.group(group))
        .map(|card| grown(card, -slots.metrics.overlap));
    let all: Vec<Rect> = fixed.iter().copied().chain(rows).collect();
    let find = |obstacles: &[Rect]| {
        nearest(
            slots,
            controls.over,
            obstacles,
            words,
            (min_width, font_scale),
            most_lines,
        )
    };
    find(&all).or_else(|| find(&fixed))
}

/// The box clear of `obstacles` whose middle is nearest the middle band's. A taller box counts as
/// further away by twice its height, so that a question takes two lines above the stack rather
/// than a word or two on each of four lines nearer the band.
fn nearest(
    slots: &PromptSlots,
    over: f32,
    obstacles: &[Rect],
    words: (&str, Option<(&str, f32)>),
    (min_width, font_scale): (f32, f32),
    most_lines: usize,
) -> Option<Rect> {
    let height = |width: f32| words_height(words, width, font_scale, slots);
    let line = slots.metrics.pill_text * font_scale * type_style::TITLE.line_height;
    let (top, bottom) = (slots.clearance.y, over.min(slots.strip_top()));
    let middle = slots.middle.centre().y;
    let least = min_width.max(slots.metrics.button_min_width);
    let one_line = height(slots.pill_width(words.0).max(slots.bar.width));
    let mut best: Option<Rect> = None;
    for extra in 0..most_lines {
        let tall = one_line + line * extra as f32;
        let edges = obstacles
            .iter()
            .flat_map(|obstacle| [obstacle.bottom(), obstacle.y - tall]);
        for y in std::iter::once(middle - tall / 2.0).chain(edges) {
            if y < top || y + tall > bottom {
                continue;
            }
            let Some((left, right)) = widest(slots.bar, obstacles, (y, y + tall)) else {
                continue;
            };
            let bounds = rect(left, y, right - left, tall);
            let away = |bounds: Rect| (bounds.centre().y - middle).abs() + 2.0 * bounds.height;
            if bounds.width >= least
                && height(bounds.width) <= tall + Rect::ROUNDING
                && best.is_none_or(|best| away(bounds) < away(best))
            {
                best = Some(bounds);
            }
        }
    }
    best
}

/// The widest part of `bar` that no obstacle crosses between the two heights.
fn widest(bar: Rect, obstacles: &[Rect], (top, bottom): (f32, f32)) -> Option<(f32, f32)> {
    let mut crossing: Vec<&Rect> = obstacles
        .iter()
        .filter(|obstacle| {
            obstacle.y < bottom - Rect::ROUNDING && obstacle.bottom() > top + Rect::ROUNDING
        })
        .collect();
    crossing.sort_by(|a, b| a.x.total_cmp(&b.x));
    let mut left = bar.x;
    let mut spans = Vec::new();
    for obstacle in crossing {
        spans.push((left, obstacle.x.min(bar.right())));
        left = left.max(obstacle.right());
    }
    spans.push((left, bar.right()));
    spans
        .into_iter()
        .filter(|(left, right)| right > left)
        .max_by(|a, b| (a.1 - a.0).total_cmp(&(b.1 - b.0)))
}
