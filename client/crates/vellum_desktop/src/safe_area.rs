//! How far a screen's unsafe edges reach into a window's view. On a Mac laptop with a camera
//! notch, the screen reports a band at its top that the notch covers. A view that reaches the
//! screen's top edge, as one in full screen does, must keep its text below that band.

/// A rectangle in screen points, with the y axis pointing up as `AppKit`'s screen coordinates
/// do: `y` is the bottom edge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// Distances in points from each edge.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Edges {
    pub top: f64,
    pub left: f64,
    pub bottom: f64,
    pub right: f64,
}

/// The part of the band `unsafe_edges` along each edge of `screen` that `view` overlaps, in
/// points from the view's own edges. Each is zero where the view stays clear of that band and
/// never more than the view's size.
pub fn overlap(screen: Rect, unsafe_edges: Edges, view: Rect) -> Edges {
    let (width, height) = (view.width.max(0.0), view.height.max(0.0));
    let screen_top = screen.y + screen.height;
    let screen_right = screen.x + screen.width;
    Edges {
        top: (view.y + view.height - (screen_top - unsafe_edges.top)).clamp(0.0, height),
        left: (screen.x + unsafe_edges.left - view.x).clamp(0.0, width),
        bottom: (screen.y + unsafe_edges.bottom - view.y).clamp(0.0, height),
        right: (view.x + view.width - (screen_right - unsafe_edges.right)).clamp(0.0, width),
    }
}

#[cfg(test)]
mod tests {
    use super::{Edges, Rect, overlap};

    /// A 16-inch `MacBook` Pro's display, whose notch covers the top 32 points.
    const SCREEN: Rect = Rect {
        x: 0.0,
        y: 0.0,
        width: 1728.0,
        height: 1117.0,
    };
    const NOTCH: Edges = Edges {
        top: 32.0,
        left: 0.0,
        bottom: 0.0,
        right: 0.0,
    };

    #[test]
    fn a_view_filling_the_screen_keeps_below_the_notch() {
        assert_eq!(
            overlap(SCREEN, NOTCH, SCREEN),
            Edges {
                top: 32.0,
                ..Edges::default()
            }
        );
    }

    #[test]
    fn a_window_below_the_menu_bar_has_no_inset() {
        let view = Rect {
            x: 100.0,
            y: 200.0,
            width: 1200.0,
            height: 800.0,
        };
        assert_eq!(overlap(SCREEN, NOTCH, view), Edges::default());
    }

    #[test]
    fn a_view_on_a_second_screen_measures_from_that_screen() {
        let screen = Rect {
            x: 1728.0,
            y: -200.0,
            ..SCREEN
        };
        assert_eq!(
            overlap(screen, NOTCH, screen),
            Edges {
                top: 32.0,
                ..Edges::default()
            }
        );
    }
}
