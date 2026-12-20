//! The rack follows demand over time. A card can cross an entire window
//! in one frame, but the train must still accelerate, brake and reverse.
use kit_frame::frame::{Band, Frame, Vfx};

use super::{Scene, model};

const STROKE: f32 = 250.;

#[derive(Default)]
pub(super) struct Motion {
    previous: Option<f32>,
    leaves: [Leaf; 4],
}

#[derive(Default)]
struct Leaf {
    position: f32,
    speed: f32,
    clearance_time: f32,
    occupied_time: f32,
}

impl Leaf {
    fn advance(&mut self, target: f32, dt: f32) {
        // Wait for the layout to settle before engaging the rack.
        self.occupied_time = if target > 0. {
            self.occupied_time + dt
        } else {
            0.
        };
        let error = target - self.position;
        // Keep the deck extended across brief gaps between successive
        // cards. Brake immediately even when waiting to retract.
        self.clearance_time = if error < 0. {
            self.clearance_time + dt
        } else {
            0.
        };
        let minimum = if self.clearance_time >= 0.28 {
            -120.
        } else {
            0.
        };
        // A critically damped spring near the target, with a governor
        // limiting cruise speed on long strokes. Units are model lengths
        // per second. Preserve velocity when the destination changes.
        let maximum = if self.occupied_time >= 0.10 { 160. } else { 0. };
        let cruise = (4. * error).clamp(minimum, maximum);
        self.speed += (cruise - self.speed) * (1. - (-16. * dt).exp());
        self.position = (self.position + self.speed * dt).clamp(0., STROKE);
        if error.abs() < 0.01 && self.speed.abs() < 0.1 {
            self.position = target;
            self.speed = 0.;
        }
    }
}

impl Scene {
    pub(in crate::enhanced) fn travel(
        &mut self,
        frame: &Frame,
        scale: f32,
        floor: Option<f32>,
        upper: &mut [f32; 4],
    ) -> [f32; 4] {
        let Some(z) = floor else {
            if frame.inset.is_none() {
                self.motion.previous = None;
            }
            return [0.; 4];
        };
        let (_, shift, _) = kit_frame::frame::clockwork_fit(frame.view_projection);
        let [left, right] = demand(frame, scale, z, shift);
        // Project the far edge onto the glass. Both shutters slide from a
        // pocket beneath the fixed plate, driven by the nearest pile.
        let inv = frame.view_projection.inverse();
        let a = inv.project_point3(glam::Vec3::new(1., 1., 0.));
        let b = inv.project_point3(glam::Vec3::ONE);
        let edge = (a + (b - a) * ((z - a.z) / (b.z - a.z))) / scale;
        let draw = frame.draws[..frame.opaque as usize]
            .iter()
            .find(|d| d.is_tabletop() && d.cradle().is_none());
        // Use some of the extra width between the clock and the piles
        // on wide screens, so the library need not cover the entire train.
        let offset = (edge.x - 515.) * 0.60;
        let covers = draw.map_or([0.; 2], |d| {
            let cover = |i: usize| {
                (d.params[i] * edge.x - edge.x + offset + model::POCKET + 17.).clamp(0., STROKE)
            };
            [cover(0), cover(1)]
        });
        *upper = [offset, edge.y, covers[0], covers[1]];
        let target = [left, right, covers[0], covers[1]];
        if frame.reduced_motion() {
            self.motion.previous = None;
            return [-target[0], target[1], 0., 0.];
        }
        let first = frame.bands[Band::TableMarks as usize] as usize;
        let end = frame.bands[Band::RaisedMarks as usize] as usize;
        let clock = frame.draws[first..end]
            .iter()
            .find(|d| d.is_vfx() && d.uv[0] == Vfx::Ambient as u16)
            .map(|d| d.params[0]);
        let elapsed = clock.zip(self.motion.previous).map(|(now, then)| {
            // The ambient clock wraps every 1000 seconds.
            let delta = now - then;
            if delta < -999. { delta + 1000. } else { delta }
        });
        self.motion.previous = clock;
        if let Some(dt) = elapsed.filter(|dt| *dt >= 0.) {
            // A paused frame does no work. Bound catch-up after a stall
            // and keep the integration steps short even on slow displays.
            let mut remaining = dt.min(0.05);
            while remaining > 0. {
                let step = remaining.min(1. / 120.);
                for (leaf, goal) in self.motion.leaves.iter_mut().zip(target) {
                    leaf.advance(goal, step);
                }
                remaining -= step;
            }
        } else {
            // A new scene, still picture or backwards seek starts settled.
            self.motion.leaves = target.map(|position| Leaf {
                position,
                ..Leaf::default()
            });
        }
        let [left, right, west, east] = &self.motion.leaves;
        upper[2] = west.position;
        upper[3] = east.position;
        let angle = (clock.unwrap_or_default() % 125.) * std::f32::consts::TAU / 125.;
        [-left.position, right.position, angle, 0.]
    }
}

// Project the corners of each resting card onto the deck along the
// viewing rays so that a tapped card gets room for its long edge.
// The inverse projection gives the eye (or a direction for an overhead
// orthographic view) in homogeneous coordinates.
fn demand(frame: &Frame, scale: f32, floor: f32, shift: f32) -> [f32; 2] {
    use glam::{Vec4, Vec4Swizzles};
    let eye = frame.view_projection.inverse() * Vec4::Z;
    let mut reach = [0.0_f32; 2];
    for card in &frame.table_cards {
        let transform = card.transform();
        let center = card.position;
        let u = transform.transform_vector3(glam::Vec3::X * (frame.card.x * 0.5));
        let v = transform.transform_vector3(glam::Vec3::Y * (frame.card.y * 0.5));
        let mut far = [f32::NEG_INFINITY; 2];
        let mut top = f32::NEG_INFINITY;
        let mut bottom = f32::INFINITY;
        for p in [
            center - u - v,
            center - u + v,
            center + u - v,
            center + u + v,
        ] {
            let ray = eye.xyz() - p * eye.w;
            let point = (p + ray * ((floor - p.z) / ray.z)) / scale;
            far[0] = far[0].max(-point.x);
            far[1] = far[1].max(point.x);
            top = top.max(point.y);
            bottom = bottom.min(point.y);
        }
        // The opening narrows towards the land rows. Continue along a
        // tangent near the end of the arch to avoid a sudden jump when
        // the nearest corner leaves the slot.
        let radius = model::HALF_HEIGHT;
        let near = bottom.max(-top).max(0.);
        let y = near.min(0.985 * radius);
        let chord = (radius * radius - y * y).sqrt();
        let setback = radius - chord + (near - y) * y / chord;
        for side in 0..2 {
            reach[side] = reach[side].max(far[side] - setback);
        }
    }
    // Ask for clearance before the leading corner meets the brass.
    let stroke = |x: f32| {
        let t = ((x - shift - model::LIP + 66.) / 300.).clamp(0., 1.);
        STROKE * t * t * (3. - 2. * t)
    };
    reach.map(stroke)
}
