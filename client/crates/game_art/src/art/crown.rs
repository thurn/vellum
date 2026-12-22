//! The crown on the monarch's badge.

use kit_base::tokens::color;
use kit_ui::element::{Element, Position, Shown, holder};

/// The outline runs from one end of the band over three points to the other end.
/// Coordinates are in twelfths of the crown's height.
const OUTLINE: [[f32; 2]; 7] = [
    [3.8, 9.4],
    [1.0, 3.4],
    [5.5, 5.9],
    [9.0, 1.0],
    [12.5, 5.9],
    [17.0, 3.4],
    [14.2, 9.4],
];

/// A gold crown with a taller center point and a broad band.
#[must_use]
pub fn crown(height: f32) -> Element {
    let unit = height / 12.0;
    let band = holder()
        .position(Position::Absolute)
        .inset([Some(8.9 * unit), None, None, Some(3.0 * unit)])
        .width(12.0 * unit)
        .height(3.0 * unit)
        .radius(0.9 * unit)
        .background(color::GOLD)
        .passes(true);
    holder()
        .width(18.0 * unit)
        .height(height)
        .passes(true)
        .children(
            OUTLINE
                .array_windows()
                .map(|&[[from_x, from_y], [to_x, to_y]]| {
                    let dx = to_x - from_x;
                    let dy = to_y - from_y;
                    let mut stroke = holder()
                        .position(Position::Absolute)
                        .inset([
                            Some(from_y.min(to_y) * unit),
                            None,
                            None,
                            Some(from_x.min(to_x) * unit),
                        ])
                        .width(dx.abs() * unit)
                        .height(dy.abs() * unit)
                        .color(color::GOLD)
                        .passes(true);
                    stroke.shows = Some(Shown::Diagonal {
                        rising: dx * dy < 0.0,
                        thickness: 1.8 * unit,
                    });
                    stroke
                }),
        )
        .child(band)
}
