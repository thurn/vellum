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
    let max_x = (area.x + area.width - size.x).max(area.x);
    let max_y = (area.y + area.height - size.y).max(area.y);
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
        c.x < corner.x + size.x
            && c.x + c.width > corner.x
            && c.y < top + size.y
            && c.y + c.height > top
    };
    let toggle_hit = toggle.filter(|toggle| overlaps(toggle, corner.y));
    let control_bottom = controls
        .iter()
        .filter(|c| overlaps(c, corner.y) && c.y < corner.y)
        .map(|c| c.y + c.height)
        .reduce(f32::max);
    let Some(first_bottom) = toggle_hit
        .map(|t| t.y + t.height)
        .into_iter()
        .chain(control_bottom)
        .reduce(f32::max)
    else {
        return corner;
    };
    let margin = space::S;
    let below = first_bottom + margin;
    let mut y = below;
    while y + size.y <= area.y + area.height {
        let Some(bottom) = controls
            .iter()
            .filter(|c| overlaps(c, y))
            .map(|c| c.y + c.height)
            .reduce(f32::max)
        else {
            return Vec2::new(corner.x, y);
        };
        y = bottom + margin;
    }
    if below + size.y <= area.y + area.height {
        return Vec2::new(corner.x, below);
    }
    if let Some(toggle) = toggle_hit {
        let right = toggle.x + toggle.width + margin;
        if right + size.x <= area.x + area.width {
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
        c.x < corner.x + size.x
            && c.x + c.width > corner.x
            && c.y < top + size.y
            && c.y + c.height > top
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
        c.x < left + size.x
            && c.x + c.width > left
            && c.y < corner.y + size.y
            && c.y + c.height > corner.y
    };
    if !controls.iter().any(|c| hits(c, corner.x)) {
        return corner;
    }
    let margin = space::S;
    let clear = |left: f32| {
        !controls.iter().any(|c| hits(c, left)) && !toggle.is_some_and(|t| hits(&t, left))
    };
    let mut x = corner.x;
    while x + size.x <= area.x + area.width {
        if clear(x) {
            return Vec2::new(x, corner.y);
        }
        let Some(right) = controls
            .iter()
            .chain(toggle.iter())
            .filter(|c| hits(c, x))
            .map(|c| c.x + c.width)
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

#[cfg(test)]
mod tests {
    use super::{avoid_controls_horizontally, clear_of_toggle};
    use kit_base::tokens::space;
    use kit_ui::input::Rect;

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
