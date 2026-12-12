//! The mark on the badge of a player who can't gain life.

use kit_base::tokens::color;
use kit_ui::element::{Element, Position, holder};

/// The mark's width over its height.
const ASPECT: f32 = 1.0;

/// A life cross `height` points tall in the life total's color, struck through by a bar in the
/// color of lost life, drawn from the same rounded fills as the monarch's crown. No recording
/// shows a player who can't gain life, so Vellum draws its own mark.
#[must_use]
pub fn struck_cross(height: f32) -> Element {
    let width = height * ASPECT;
    let unit = height / 12.0;
    // Each fill as x, y, width, height and the color, in twelfths of the mark's height.
    let fills = [
        (4.5, 0.5, 3.0, 11.0, color::LIFE),
        (0.5, 4.5, 11.0, 3.0, color::LIFE),
        (0.0, 5.0, 12.0, 2.0, color::STAT_DOWN),
    ];
    holder()
        .width(width)
        .height(height)
        .passes(true)
        .children(fills.map(|(x, y, w, h, fill)| {
            holder()
                .position(Position::Absolute)
                .inset([Some(y * unit), None, None, Some(x * unit)])
                .width(w * unit)
                .height(h * unit)
                .radius(unit * 0.6)
                .background(fill)
                .passes(true)
        }))
}
