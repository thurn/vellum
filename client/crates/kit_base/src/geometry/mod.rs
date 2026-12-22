//! Surface geometry, and the dimensions of the card mesh.

pub mod plane;
mod row_window;
pub use row_window::RowWindow;

use glam::Vec2;

use crate::data::profiles::SizeClass;

/// A rectangle with its top left corner at (`x`, `y`). It is in logical points unless the field
/// holding it says otherwise (a frame's clips are in physical pixels).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Rect {
    /// The slack for float rounding when two edges are computed by different paths that should
    /// meet: a hundredth of a logical point.
    pub const ROUNDING: f32 = 0.01;

    // Each method is `#[inline]`: hit testing and focus search call them millions of times in
    // one batch of interface checks, and without it another crate cannot inline them.

    /// Whether `inner` lies wholly inside the rectangle, letting each edge of `inner` stick out
    /// by up to `slack` (`Rect::ROUNDING` for rounding alone, `0.0` for none).
    #[inline]
    #[must_use]
    pub fn encloses(self, inner: Self, slack: f32) -> bool {
        inner.x >= self.x - slack
            && inner.y >= self.y - slack
            && inner.right() <= self.right() + slack
            && inner.bottom() <= self.bottom() + slack
    }

    /// The point halfway across and halfway down the rectangle.
    #[inline]
    #[must_use]
    pub fn centre(self) -> Vec2 {
        Vec2::new(self.x + self.width / 2.0, self.y + self.height / 2.0)
    }

    /// The x of the right edge.
    #[inline]
    #[must_use]
    pub fn right(self) -> f32 {
        self.x + self.width
    }

    /// The y of the bottom edge.
    #[inline]
    #[must_use]
    pub fn bottom(self) -> f32 {
        self.y + self.height
    }

    /// Whether `point` lies inside the rectangle or on its edge.
    #[inline]
    #[must_use]
    pub fn contains(self, point: Vec2) -> bool {
        point.x >= self.x
            && point.x <= self.right()
            && point.y >= self.y
            && point.y <= self.bottom()
    }
}

/// A size in logical points.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Size {
    pub width: f32,
    pub height: f32,
}

impl Size {
    /// Project a logical point from the top left into normalized device coordinates.
    #[must_use]
    pub fn ndc(self, x: f32, y: f32) -> Vec2 {
        Vec2::new(x / self.width * 2.0 - 1.0, 1.0 - y / self.height * 2.0)
    }

    /// Project normalized device coordinates into logical points from the top left.
    #[must_use]
    pub fn screen(self, at: Vec2) -> Vec2 {
        Vec2::new(
            f32::midpoint(at.x, 1.0) * self.width,
            f32::midpoint(1.0, -at.y) * self.height,
        )
    }
}

/// A band of the window, in logical points from its top edge.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Band {
    pub top: f32,
    pub height: f32,
}

impl Band {
    #[must_use]
    pub fn between(top: f32, bottom: f32) -> Self {
        Self {
            top,
            height: bottom - top,
        }
    }

    #[must_use]
    pub fn bottom(self) -> f32 {
        self.top + self.height
    }

    #[must_use]
    pub fn middle(self) -> f32 {
        self.top + self.height / 2.0
    }
}

/// Which screen axis advances through an arranged container.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScrollAxis {
    Horizontal,
    Vertical,
}

/// A viewport into an ordered list of groups.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GroupWindow {
    /// The first group in view.
    pub first: usize,
    /// The number of visible groups.
    pub shown: usize,
    /// The largest requested first group that the container can accept.
    pub last: usize,
    pub axis: ScrollAxis,
}

/// How far in from each edge of the surface its clear area starts, in logical points.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Insets {
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
    pub left: f32,
}

/// The window the table is drawn in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Window {
    pub size: Size,
    /// Physical pixels per logical point.
    pub scale: f32,
    pub safe_area: Insets,
    /// Height in logical points of the on-screen keyboard covering the bottom of the window.
    pub keyboard: f32,
    /// The host data's selected size class, once the client has received this window.
    pub size_class: Option<SizeClass>,
}

impl Window {
    /// The window's safe area rectangle in logical points.
    #[must_use]
    pub const fn safe_rect(self) -> Rect {
        Rect {
            x: self.safe_area.left,
            y: self.safe_area.top,
            width: (self.size.width - self.safe_area.left - self.safe_area.right).max(0.0),
            height: (self.size.height - self.safe_area.top - self.safe_area.bottom).max(0.0),
        }
    }

    /// The window's safe area with the bottom edge raised to clear any on-screen keyboard.
    #[must_use]
    pub const fn visible_insets(self) -> Insets {
        let bottom = if self.keyboard > self.safe_area.bottom {
            self.keyboard
        } else {
            self.safe_area.bottom
        };
        Insets {
            bottom,
            ..self.safe_area
        }
    }

    /// The window's safe area rectangle above any on-screen keyboard, in logical points.
    #[must_use]
    pub const fn visible_rect(self) -> Rect {
        let insets = self.visible_insets();
        Rect {
            x: insets.left,
            y: insets.top,
            width: (self.size.width - insets.left - insets.right).max(0.0),
            height: (self.size.height - insets.top - insets.bottom).max(0.0),
        }
    }
}

impl Default for Window {
    fn default() -> Self {
        Self {
            size: Size {
                width: 1440.0,
                height: 900.0,
            },
            scale: 1.0,
            safe_area: Insets::default(),
            keyboard: 0.0,
            size_class: None,
        }
    }
}

/// `rect` scaled by `zoom`'s scale about its point.
pub fn zoom_rect(rect: Rect, (pivot, scale): (Vec2, f32)) -> Rect {
    Rect {
        x: pivot.x + (rect.x - pivot.x) * scale,
        y: pivot.y + (rect.y - pivot.y) * scale,
        width: rect.width * scale,
        height: rect.height * scale,
    }
}
