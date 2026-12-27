//! The mat uses an orthographic projection onto the camera's screen plane. Foreshortening
//! the y axis keeps the pointer mapping exact even at the far corners of a large mat.

use game_table::profiles::Profile;
use glam::Vec2;
use kit_base::data::pointer::ThrowTuning;
use kit_base::data::profiles::SizeClass;
use kit_base::geometry::Rect;
use kit_base::tokens::{size, space, type_style};
use vellum_protocol::throw::{GAP, HEIGHT, Mat, Release, WIDTH};

const REFERENCE_COLUMNS: f32 = 5.0; // scene-literals: 5.0 is the fixed mat width for measuring speed.

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    pub mat: Mat,
    pub tuning: ThrowTuning,
    pub origin: Vec2,
    pub scale: Vec2,
    pub velocity_scale: Vec2,
    pub offset: Vec2,
    pub home: Vec2,
    pub target: f32,
    pub heading: Vec2,
    /// Where the Practice and Auto-throw buttons hang, each with the fraction of its
    /// width that lies left of the point.
    pub buttons: [(Vec2, f32); 2],
}

#[allow(
    clippy::cast_precision_loss,
    reason = "mat coordinates fit in the mantissa"
)]
impl Layout {
    #[must_use]
    pub fn new(profile: Profile, mat: Mat, tuning: ThrowTuning, font_scale: f32) -> Self {
        let area = profile.window().safe_rect();
        let tilt = tuning.tilt_degrees.to_radians().cos();
        let target = profile.data().checks.target_points;
        let button_height = size::BUTTON_HEIGHT.max(target);
        // Anchor the heading by its top edge so larger text scales grow downward instead of
        // crossing the top of the safe area, and leave room beneath it before the mat begins.
        let heading = Vec2::new(area.centre().x, area.y + space::L);
        let heading_height = type_style::TITLE.size * type_style::TITLE.line_height * font_scale;
        let top = heading.y + heading_height + space::M;
        let edge = area.bottom() - space::M;
        // A tall window has no room for a button on either side of the card, so there the
        // buttons take a row each below it.
        let tall = area.height > area.width;
        let row = button_height + space::S;
        let bottom = if tall { edge - 2.0 * row } else { edge };
        let width = (area.width - space::L * 2.0).max(1.0);
        let height = (bottom - top).max(1.0);
        let rows = f32::from(mat.rows());
        let pitch = (HEIGHT + GAP) as f32 * tilt;
        let fit = |columns: f32, rows: f32| {
            let across = width / (columns * (WIDTH + GAP) as f32);
            let down = height / ((rows + tuning.runway_rows) * pitch);
            Vec2::new(1.0, tilt) * across.min(down)
        };
        let mut scale = fit(f32::from(mat.columns.max(1)), rows);
        let room = (height - button_height - space::S).max(1.0);
        scale *= (room / (rows.max(1.0) * pitch * scale.x)).min(1.0);
        let home = Vec2::new(
            heading.x,
            bottom - (scale.y * HEIGHT as f32).max(button_height) / 2.0,
        );
        let origin = Vec2::new(heading.x, top + rows * pitch * scale.x / 2.0);
        let buttons = if tall {
            let lower = Vec2::new(heading.x, edge - button_height / 2.0);
            [(lower - Vec2::Y * row, 0.5), (lower, 0.5)]
        } else {
            [
                (Vec2::new(area.x + space::M, home.y), 0.0),
                (Vec2::new(area.right() - space::M, home.y), 1.0),
            ]
        };
        let offset = if profile.size_class() == SizeClass::Compact {
            Vec2::Y * tuning.finger_offset_points
        } else {
            Vec2::ZERO
        };
        Self {
            mat,
            tuning,
            origin,
            scale,
            offset,
            home,
            target,
            heading,
            buttons,
            // A fixed reference keeps a flick equally fast as the board fills up.
            velocity_scale: fit(REFERENCE_COLUMNS, 1.0) * super::UNITS_PER_MM,
        }
    }

    /// A card lying still over the mat point `center`, within the throw's bounds.
    #[allow(
        clippy::cast_possible_truncation,
        reason = "the protocol uses rounded integer coordinates"
    )]
    pub fn resting(self, center: Vec2) -> Release {
        Release {
            x: center.x.round() as i32,
            y: center.y.round() as i32,
            ..Release::default()
        }
        .clamped(&self.mat)
    }

    /// Where direction input starts the aim: where the card waits to be picked up.
    pub fn start(self) -> Vec2 {
        (self.home - self.origin) / self.scale
    }

    /// `aim` moved one step, within the throw's bounds.
    pub fn nudged(self, aim: Vec2, direction: Vec2) -> Vec2 {
        let step = self.tuning.aim_step_mm * super::UNITS_PER_MM;
        let moved = self.resting(aim + direction * step);
        Vec2::new(moved.x as f32, moved.y as f32)
    }

    pub fn size(self) -> Vec2 {
        self.scale * Vec2::new(WIDTH as f32, HEIGHT as f32)
    }

    pub fn cell(self, index: u16) -> Rect {
        let (x, y) = self.mat.center(index);
        bounds(
            self.origin + Vec2::new(x as f32, y as f32) * self.scale,
            self.size(),
        )
    }
}

pub fn bounds(center: Vec2, size: Vec2) -> Rect {
    Rect {
        x: center.x - size.x / 2.0,
        y: center.y - size.y / 2.0,
        width: size.x,
        height: size.y,
    }
}
