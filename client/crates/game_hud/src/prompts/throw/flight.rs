//! Draw the same release and landing for a local throw or a recorded one.

use core::time::Duration;
use std::f32::consts::PI;

use game_table::faces::{CARD_BACK, Faces};
use glam::{Affine3A, Quat, Vec2, Vec3};
use kit_base::geometry::plane::ScreenPlane;
use kit_base::tokens::{color, size};
use kit_frame::frame::{Band, Draw, FrameBuilder};
use kit_ui::input::{FaceId, FaceSize};
use vellum_protocol::throw::{Release, Rest, land, touched};

use super::layout::{Layout, bounds};

const DEPTH_SCALE: f32 = 0.001; // scene-literals: 0.001 keeps mesh depth below a tenth of a millimeter.

#[derive(Clone, Copy, Debug)]
pub struct Flight {
    pub release: Release,
    pub rest: Rest,
    pub start: u64,
}

impl Flight {
    #[must_use]
    pub fn new(release: Release, start: u64) -> Self {
        Self {
            release,
            rest: land(release),
            start,
        }
    }

    pub(super) fn finished(self, tuning: kit_base::data::pointer::ThrowTuning, now: u64) -> bool {
        let millis = u64::from(tuning.flight_ms) + u64::from(tuning.result_ms);
        now.saturating_sub(self.start) >= millis * 1_000_000
    }

    /// The final half turn takes longer, but the entire flight has a fixed duration.
    #[expect(
        clippy::cast_precision_loss,
        reason = "the spin of a short toss is below 180,000"
    )]
    fn turns(self, fraction: f32, speed: f32) -> f32 {
        let half_turns = u16::try_from(self.rest.spin / 180_000).unwrap_or_default();
        let fast = f32::from(half_turns.saturating_sub(1));
        let elapsed = fraction * (fast + speed.recip());
        if half_turns == 0 {
            // A short toss rocks back onto its front.
            let angle = self.rest.spin as f32 / super::MILLIDEGREES;
            return (fraction * PI).sin() * angle.to_radians();
        }
        PI * (elapsed.min(fast) + (elapsed - fast).max(0.0) * speed)
    }

    pub fn draw(self, now: u64, layout: Layout, card: &Card<'_>, builder: &mut FrameBuilder) {
        let tuning = layout.tuning;
        let elapsed = Duration::from_nanos(now.saturating_sub(self.start));
        let duration = Duration::from_millis(u64::from(tuning.flight_ms));
        let t = (elapsed.as_secs_f32() / duration.as_secs_f32()).min(1.0);
        if elapsed >= duration {
            for cell in touched(&layout.mat, &self.rest) {
                let center = layout.cell(cell).centre();
                let outline = layout.size() + Vec2::splat(2.0 * size::ORDER_ITEM_RING);
                let rect = bounds(center, outline);
                let ring = Draw::panel(
                    card.plane.layer_transform(rect),
                    [0; 4],
                    color::GOLD,
                    outline,
                    size::ORDER_ITEM_RADIUS,
                    size::ORDER_ITEM_RING,
                );
                builder.draw(Band::Layer, ring);
            }
        }
        let point =
            position(self.release.x, self.release.y).lerp(position(self.rest.x, self.rest.y), t);
        let arc = t * (1.0 - t) / kit_base::tokens::ratio::QUARTER;
        let height = (1.0 - t) * tuning.lift_mm + tuning.apex_mm * arc;
        let angle = self.turns(t, tuning.last_half_speed);
        card.draw(
            layout,
            self.release,
            Pose {
                point,
                height,
                angle,
            },
            builder,
        );
    }
}

#[derive(Clone, Copy)]
struct Pose {
    point: Vec2,
    height: f32,
    angle: f32,
}

#[allow(
    clippy::cast_precision_loss,
    reason = "the mat fits in single precision"
)]
fn position(x: i32, y: i32) -> Vec2 {
    Vec2::new(x as f32, y as f32)
}

pub struct Card<'a> {
    pub face: FaceId,
    pub faces: &'a Faces,
    pub plane: &'a ScreenPlane,
}

impl Card<'_> {
    pub(super) fn held(&self, layout: Layout, release: Release, builder: &mut FrameBuilder) {
        let pose = Pose {
            point: position(release.x, release.y),
            height: layout.tuning.lift_mm,
            angle: 0.0,
        };
        self.draw(layout, release, pose, builder);
    }

    #[allow(
        clippy::cast_precision_loss,
        reason = "yaw and speed are bounded by Release::clamped"
    )]
    fn draw(&self, layout: Layout, release: Release, pose: Pose, builder: &mut FrameBuilder) {
        let center = layout.origin + pose.point * layout.scale;
        let tilt = layout.tuning.tilt_degrees.to_radians();
        let heading = -(release.yaw as f32 / super::MILLIDEGREES).to_radians();
        let yaw = Quat::from_rotation_z(heading);
        let flat = layout.size();
        let size = Vec2::new(flat.x, flat.y / tilt.cos());
        let shadow = self.plane.layer_transform(bounds(center, flat))
            * Affine3A::from_scale(size.recip().extend(1.0))
            * Affine3A::from_quat(yaw)
            * Affine3A::from_scale(size.extend(1.0));
        builder.draw(
            Band::Layer,
            Draw::panel(
                shadow,
                color::TRAY_SHADE,
                [0; 4],
                flat,
                size::ORDER_ITEM_RADIUS,
                0.0,
            ),
        );

        let velocity = Vec2::new(release.vx as f32, release.vy as f32);
        let axis = Vec3::new(-velocity.y, -velocity.x, 0.0)
            .try_normalize()
            .unwrap_or(Vec3::X);
        let tumble = Quat::from_axis_angle(axis, pose.angle);
        // An odd half turn reflects the long edge about the tumble axis. Twist
        // back through that angle so either resting face has the recorded yaw.
        let skew = heading - axis.y.atan2(axis.x);
        let correction = (skew + PI * 0.5).rem_euclid(PI) - PI * 0.5;
        let twist = Quat::from_rotation_z(correction * (1.0 - pose.angle.cos()));
        let rotation = Quat::from_rotation_x(-tilt) * twist * tumble * yaw;
        let raised =
            center - Vec2::Y * pose.height * super::UNITS_PER_MM * layout.scale.x * tilt.sin();
        // Rotate in millimeters, then project onto the same plane as the upright cells.
        // The small depth component keeps front and back distinct without perspective drift.
        let transform = self.plane.layer_transform(bounds(raised, size))
            * Affine3A::from_scale(builder.card().recip().extend(DEPTH_SCALE))
            * Affine3A::from_quat(rotation);
        let (quality, face, back) =
            if let Some([face, back]) = self.faces.full_layers(Some(self.face)) {
                (FaceSize::Full, face, back)
            } else {
                (
                    FaceSize::Board,
                    self.faces.board_layer_of(self.face).unwrap_or_default(),
                    self.faces.board_layer_of(CARD_BACK).unwrap_or_default(),
                )
            };
        builder.draw(
            Band::Layer,
            Draw::card(transform, [255; 4], quality, face, back, 0.0, 0.0),
        );
    }
}
