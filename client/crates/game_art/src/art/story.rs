//! The open book on the badge of an enduring story.

use kit_base::tokens::color;
use kit_ui::element::{Element, Position, holder};

/// The book's width over its height.
const ASPECT: f32 = 1.5;

/// An open book `height` points tall, drawn from the same rounded fills as the monarch's crown:
/// two gold pages that meet at a taller spine, each with three dark lines of writing.
#[must_use]
pub fn book(height: f32) -> Element {
    let unit = height / 12.0;
    let page = color::GOLD;
    let ink = color::TIP;
    // Each fill as x, y, width, height and corner radius in twelfths of the book's height.
    let fills: [([f32; 5], [u8; 4]); 9] = [
        // The pages and the spine between them.
        ([0.0, 1.5, 8.6, 9.0, 1.0], page),
        ([9.4, 1.5, 8.6, 9.0, 1.0], page),
        ([8.2, 2.5, 1.6, 9.0, 0.6], page),
        // The writing.
        ([1.6, 3.6, 5.2, 1.0, 0.3], ink),
        ([1.6, 5.6, 5.2, 1.0, 0.3], ink),
        ([1.6, 7.6, 3.6, 1.0, 0.3], ink),
        ([11.2, 3.6, 5.2, 1.0, 0.3], ink),
        ([11.2, 5.6, 5.2, 1.0, 0.3], ink),
        ([11.2, 7.6, 3.6, 1.0, 0.3], ink),
    ];
    holder()
        .width(height * ASPECT)
        .height(height)
        .passes(true)
        .children(fills.map(|([x, y, w, h, r], fill)| {
            holder()
                .position(Position::Absolute)
                .inset([Some(y * unit), None, None, Some(x * unit)])
                .width(w * unit)
                .height(h * unit)
                .radius(r * unit)
                .background(fill)
                .passes(true)
        }))
}
