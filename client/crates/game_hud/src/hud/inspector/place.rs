//! Places the card inspector float inside its area and clear of HUD controls and the log toggle.

use glam::Vec2;
use kit_base::tokens::space;
use kit_ui::input::Rect;

/// Places the inspector float's `corner` inside `area`, nudging clear of `controls` and
/// `toggle`.
pub(super) fn place_inspector_corner(
    corner: Vec2,
    size: Option<Vec2>,
    area: Rect,
    toggle: Option<Rect>,
    controls: &[Rect],
) -> Vec2 {
    let corner = clamp_to_area(corner, size, area);
    let corner = avoid_controls(corner, size, area, controls);
    let corner = clear_of_toggle(corner, size, area, toggle, controls);
    avoid_controls_horizontally(corner, size, area, toggle, controls)
}

/// Clamps a float's top-left `corner` so that a box of `size` stays inside `area` where it fits.
fn clamp_to_area(corner: Vec2, size: Option<Vec2>, area: Rect) -> Vec2 {
    let Some(size) = size else {
        return corner;
    };
    let max_x = (area.right() - size.x).max(area.x);
    let max_y = (area.bottom() - size.y).max(area.y);
    Vec2::new(corner.x.clamp(area.x, max_x), corner.y.clamp(area.y, max_y))
}

/// Moves a float's `corner` down below the log toggle (and any controls immediately beneath
/// it) when the float covers the toggle and still fits in `area`, or right of the toggle when
/// the box is too tall to fit below it.
fn clear_of_toggle(
    corner: Vec2,
    size: Option<Vec2>,
    area: Rect,
    toggle: Option<Rect>,
    controls: &[Rect],
) -> Vec2 {
    let Some(size) = size else {
        return corner;
    };
    let overlaps = |c: &Rect, top: f32| {
        c.x < corner.x + size.x && c.right() > corner.x && c.y < top + size.y && c.bottom() > top
    };
    let toggle_hit = toggle.filter(|toggle| overlaps(toggle, corner.y));
    let control_bottom = controls
        .iter()
        .filter(|c| overlaps(c, corner.y) && c.y < area.y + area.height * 0.4) // scene-literals: 0.4 marks top-region controls (menu, toggle, phase).
        .map(|r| r.bottom())
        .reduce(f32::max);
    let Some(first_bottom) = toggle_hit
        .map(Rect::bottom)
        .into_iter()
        .chain(control_bottom)
        .reduce(f32::max)
    else {
        return corner;
    };
    let margin = space::S;
    let below = first_bottom + margin;
    let mut y = below;
    while y + size.y <= area.bottom() {
        let Some(bottom) = controls
            .iter()
            .filter(|c| overlaps(c, y))
            .map(|r| r.bottom())
            .reduce(f32::max)
        else {
            return Vec2::new(corner.x, y);
        };
        y = bottom + margin;
    }
    if below + size.y <= area.bottom() {
        return Vec2::new(corner.x, below);
    }
    if let Some(toggle) = toggle_hit {
        let right = toggle.right() + margin;
        if right + size.x <= area.right() {
            return Vec2::new(right, corner.y);
        }
    }
    corner
}

/// Nudges a laid-out float's `corner` upward inside `area` when its full box (`size`) reaches
/// down into a control in `controls`, such as the Next button at the bottom right.
fn avoid_controls(corner: Vec2, size: Option<Vec2>, area: Rect, controls: &[Rect]) -> Vec2 {
    let corner = clamp_to_area(corner, size, area);
    let Some(size) = size else {
        return corner;
    };
    let overlaps = |c: &Rect, top: f32| {
        c.x < corner.x + size.x && c.right() > corner.x && c.y < top + size.y && c.bottom() > top
    };
    let margin = space::S;
    let mut y = corner.y;
    loop {
        let hit = controls
            .iter()
            .filter(|c| overlaps(c, y) && c.y > y)
            .map(|c| c.y)
            .reduce(f32::min);
        let Some(top) = hit else {
            return Vec2::new(corner.x, y);
        };
        let next_y = top - margin - size.y;
        if next_y < area.y || controls.iter().any(|c| overlaps(c, next_y)) {
            return Vec2::new(corner.x, y);
        }
        y = next_y;
    }
}

/// Shifts a laid-out float's `corner` horizontally inside `area` when its full box (`size`)
/// still overlaps a control in `controls` (for instance, a tall inspector beside the Revealed
/// Cards pill), trying right first and then left, and keeping the shift only if it stays clear
/// of `controls` and `toggle`.
fn avoid_controls_horizontally(
    corner: Vec2,
    size: Option<Vec2>,
    area: Rect,
    toggle: Option<Rect>,
    controls: &[Rect],
) -> Vec2 {
    let Some(size) = size else {
        return corner;
    };
    let hits = |c: &Rect, left: f32| {
        c.x < left + size.x && c.right() > left && c.y < corner.y + size.y && c.bottom() > corner.y
    };
    if !controls.iter().any(|c| hits(c, corner.x)) {
        return corner;
    }
    let margin = space::S;
    let clear = |left: f32| {
        !controls.iter().any(|c| hits(c, left)) && !toggle.is_some_and(|t| hits(&t, left))
    };
    let mut x = corner.x;
    while x + size.x <= area.right() {
        if clear(x) {
            return Vec2::new(x, corner.y);
        }
        let Some(right) = controls
            .iter()
            .chain(toggle.iter())
            .filter(|c| hits(c, x))
            .map(|r| r.right())
            .reduce(f32::max)
        else {
            break;
        };
        x = right + margin;
    }
    let mut x = corner.x;
    while x >= area.x {
        if clear(x) {
            return Vec2::new(x, corner.y);
        }
        let Some(left) = controls
            .iter()
            .chain(toggle.iter())
            .filter(|c| hits(c, x))
            .map(|c| c.x)
            .reduce(f32::min)
        else {
            break;
        };
        x = left - margin - size.x;
    }
    corner
}

/// The parts of the safe area above and beside a resting finger, then the
/// space below it. A contact can straddle a safe edge.
pub(super) fn finger_areas(area: Rect, at: Vec2, target: f32) -> ([Rect; 3], Rect) {
    // Reserve the full press target. An extra gap on each side can cost the
    // last readable slot beside a finger in the middle of a portrait phone.
    let radius = target / 2.0;
    let left = (at.x - radius).clamp(area.x, area.right());
    let right = (at.x + radius).clamp(area.x, area.right());
    let top = (at.y - radius).clamp(area.y, area.bottom());
    let bottom = (at.y + radius).clamp(area.y, area.bottom());
    let above = Rect {
        height: top - area.y,
        ..area
    };
    let before = Rect {
        width: left - area.x,
        ..area
    };
    let after = Rect {
        x: right,
        width: area.right() - right,
        ..area
    };
    let below = Rect {
        y: bottom,
        height: area.bottom() - bottom,
        ..area
    };
    ([above, before, after], below)
}

/// The corner nearest `corner` at which a box of `size` inside `area` hides the middle of none
/// of `buttons`, where a press on each lands. The inspector lets a press through, so a button
/// under it looks gone but still acts. `None` when the box fits nowhere so.
pub(super) fn uncovered_corner(
    corner: Vec2,
    size: Vec2,
    area: Rect,
    buttons: &[Rect],
) -> Option<Vec2> {
    let centre = |b: &Rect| Vec2::new(b.x + b.width / 2.0, b.y + b.height / 2.0);
    let free = |at: Vec2| {
        buttons
            .iter()
            .map(centre)
            .all(|c| c.x < at.x || c.x > at.x + size.x || c.y < at.y || c.y > at.y + size.y)
    };
    if free(corner) {
        return Some(corner);
    }
    let last = Vec2::new(area.right(), area.bottom()) - size;
    if last.x < area.x || last.y < area.y {
        return None;
    }
    // The nearest free corner keeps one coordinate, or ends just beside a button's middle.
    let beside = |from: f32, low: f32, high: f32, side: f32, middle: fn(Vec2) -> f32| {
        [from, low, high]
            .into_iter()
            .chain(
                buttons
                    .iter()
                    .flat_map(move |b| [middle(centre(b)) + 1.0, middle(centre(b)) - side - 1.0]),
            )
            .filter(move |at| *at >= low && *at <= high)
    };
    let mut best: Option<Vec2> = None;
    for x in beside(corner.x, area.x, last.x, size.x, |c| c.x) {
        for y in beside(corner.y, area.y, last.y, size.y, |c| c.y) {
            let at = Vec2::new(x, y);
            let nearer =
                best.is_none_or(|b| at.distance_squared(corner) < b.distance_squared(corner));
            if nearer && free(at) {
                best = Some(at);
            }
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::{avoid_controls_horizontally, clear_of_toggle, uncovered_corner};
    use kit_base::tokens::space;
    use kit_ui::input::Rect;

    #[test]
    fn a_box_too_wide_to_clear_a_phase_toggle_fits_once_narrowed() {
        let area = Rect {
            x: 0.0,
            y: 0.0,
            width: 1440.0,
            height: 900.0,
        };
        let button = |x, y, width, height| Rect {
            x,
            y,
            width,
            height,
        };
        // A phase toggle and two cards of a choice, under a two-faced card's inspector.
        let buttons = [
            button(852.0, 80.0, 22.0, 22.0),
            button(462.0, 185.0, 200.0, 354.0),
            button(778.0, 185.0, 200.0, 354.0),
        ];
        let corner = glam::Vec2::new(860.0, 4.0);
        let wide = glam::Vec2::new(580.0, 603.0);
        assert_eq!(uncovered_corner(corner, wide, area, &buttons), None);
        let narrow = glam::Vec2::new(540.0, 570.0);
        assert_eq!(
            uncovered_corner(corner, narrow, area, &buttons),
            Some(glam::Vec2::new(879.0, 4.0))
        );
    }

    #[test]
    fn clear_of_toggle_moves_right_when_too_tall_to_fit_below() {
        let area = Rect {
            x: 0.0,
            y: 0.0,
            width: 1440.0,
            height: 900.0,
        };
        let toggle = Rect {
            x: 18.0,
            y: 18.0,
            width: 44.0,
            height: 44.0,
        };
        let corner = clear_of_toggle(
            glam::Vec2::new(24.0, 27.0),
            Some(glam::Vec2::new(230.0, 869.0)),
            area,
            Some(toggle),
            &[],
        );
        assert_eq!(corner, glam::Vec2::new(66.0, 27.0));
    }

    #[test]
    fn clear_of_toggle_moves_below_overlapping_top_controls() {
        let area = Rect {
            x: 24.0,
            y: 24.0,
            width: 1392.0,
            height: 852.0,
        };
        let revealed = Rect {
            x: 53.0,
            y: 107.0,
            width: 136.0,
            height: 28.0,
        };
        let dismiss = Rect {
            x: 195.0,
            y: 109.0,
            width: 24.0,
            height: 24.0,
        };
        let corner = clear_of_toggle(
            glam::Vec2::new(24.0, 118.0),
            Some(glam::Vec2::new(330.0, 455.0)),
            area,
            None,
            &[revealed, dismiss],
        );
        assert_eq!(corner, glam::Vec2::new(24.0, 139.0));
    }

    #[test]
    fn avoid_controls_horizontally_clears_revealed_cards_pill() {
        let area = Rect {
            x: 0.0,
            y: 0.0,
            width: 1440.0,
            height: 900.0,
        };
        let toggle = Rect {
            x: 18.0,
            y: 18.0,
            width: 44.0,
            height: 44.0,
        };
        let controls = [
            Rect {
                x: 53.0,
                y: 70.0,
                width: 169.0,
                height: 28.0,
            },
            Rect {
                x: 228.0,
                y: 72.0,
                width: 24.0,
                height: 24.0,
            },
        ];
        let corner = avoid_controls_horizontally(
            glam::Vec2::new(66.0, 57.0),
            Some(glam::Vec2::new(230.0, 839.0)),
            area,
            Some(toggle),
            &controls,
        );
        assert_eq!(corner, glam::Vec2::new(252.0 + space::S, 57.0));
    }
}
