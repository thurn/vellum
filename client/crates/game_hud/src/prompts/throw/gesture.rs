//! Velocity and bend use the finger's path. The swaying shadow affects only where the
//! card leaves the hand, so even a long hold cannot turn a stationary release into a hit.

use core::time::Duration;
use std::collections::VecDeque;
use std::f32::consts::TAU;

use glam::Vec2;
use vellum_protocol::throw::Release;

use super::layout::Layout;

#[derive(Debug)]
pub(super) struct Hold {
    start: u64,
    samples: VecDeque<(u64, Vec2)>,
    phases: [f32; 4],
}

fn seconds(nanos: u64) -> f32 {
    Duration::from_nanos(nanos).as_secs_f32()
}

impl Hold {
    pub fn new(now: u64, point: Vec2, seed: u32) -> Self {
        Self {
            start: now,
            samples: VecDeque::from([(now, point)]),
            phases: seed
                .to_le_bytes()
                .map(|byte| f32::from(byte) * TAU / (f32::from(u8::MAX) + 1.0)),
        }
    }

    pub fn sample(&mut self, now: u64, point: Vec2, layout: Layout) {
        if self.samples.back().is_some_and(|&(at, _)| at == now) {
            self.samples.pop_back();
        }
        self.samples.push_back((now, point));
        let (early, _) = windows(now, layout);
        // Keep one sample outside the window to interpolate a boundary between frames.
        while self.samples.get(1).is_some_and(|&(at, _)| at <= early) {
            self.samples.pop_front();
        }
    }

    fn at(&self, time: u64) -> Vec2 {
        let (mut before, mut point) = self.samples[0];
        for &(after, next) in self.samples.iter().skip(1) {
            if time <= after {
                return point.lerp(
                    next,
                    seconds(time.saturating_sub(before)) / seconds(after - before),
                );
            }
            before = after;
            point = next;
        }
        point
    }

    #[allow(
        clippy::cast_possible_truncation,
        reason = "the protocol uses rounded integer coordinates and speeds"
    )]
    pub fn release(&self, now: u64, layout: Layout) -> Release {
        let t = seconds(now.saturating_sub(self.start));
        let tuning = layout.tuning;
        let radius =
            (tuning.sway_start_mm + tuning.sway_growth_mm_per_second * t).min(tuning.sway_limit_mm);
        let [a, b, c, d] = self.phases;
        let [x1, x2, y1, y2] = tuning.sway_radians_per_second;
        let sway = Vec2::new(
            (x1 * t + a).sin() + (x2 * t + b).sin(),
            (y1 * t + c).sin() + (y2 * t + d).sin(),
        ) * (radius * super::UNITS_PER_MM / (2.0 * std::f32::consts::SQRT_2));
        let (early, late) = windows(now, layout);
        let point = self.at(now);
        let center = (point - layout.offset - layout.origin) / layout.scale + sway;
        let pivot = self.at(late);
        let prior = (pivot - self.at(early)) / layout.velocity_scale;
        let delta = (point - pivot) / layout.velocity_scale;
        let velocity = delta / Duration::from_millis(u64::from(tuning.speed_ms)).as_secs_f32();
        let yaw = if prior == Vec2::ZERO || delta == Vec2::ZERO {
            0.0
        } else {
            prior.angle_to(delta).to_degrees()
        };
        Release {
            x: center.x.round() as i32,
            y: center.y.round() as i32,
            vx: velocity.x.round() as i32,
            vy: velocity.y.round() as i32,
            yaw: (yaw * super::MILLIDEGREES).round() as i32,
        }
        .clamped(&layout.mat)
    }
}

fn windows(now: u64, layout: Layout) -> (u64, u64) {
    let late = now.saturating_sub(u64::from(layout.tuning.speed_ms) * 1_000_000);
    (
        late.saturating_sub(u64::from(layout.tuning.bend_ms) * 1_000_000),
        late,
    )
}
