//! Cross sections of the two dials, revolved around their axes. Depths are
//! relative to the playing surface. Even the tops of the lenses stay below it.
use std::f32::consts::{FRAC_PI_2, TAU};

use glam::{Vec2, Vec3, vec3};

const SLATE: f32 = 0.0;
const BRASS: f32 = 1.0;
const BRONZE: f32 = 2.0;
const ENAMEL: f32 = 3.0;
const GLASS: f32 = 4.0;
const GOLD: f32 = 5.0;
const SILVER: f32 = 6.0;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub(super) struct Vertex {
    position: [f32; 3],
    normal: [f32; 3],
    // The material and the dial placement and scale.
    surface: [f32; 3],
}

struct Dial {
    vertices: Vec<Vertex>,
    axis: f32,
    scale: f32,
}

impl Dial {
    fn quad(&mut self, points: [Vec3; 4], normal: Vec3, material: f32) {
        let vertices = points.map(|p| Vertex {
            position: p.to_array(),
            normal: normal.to_array(),
            surface: [material, self.axis, self.scale],
        });
        self.vertices
            .extend([0, 1, 2, 0, 2, 3].map(|i| vertices[i]));
    }

    // Each adjacent pair of (radius, height) points describes one face.
    fn arc(
        &mut self,
        centre: Vec2,
        section: &[(f32, f32)],
        material: f32,
        start: f32,
        sweep: f32,
        steps: u32,
    ) {
        let direction = |i: u32| Vec2::from_angle(start + sweep * i as f32 / steps as f32);
        for i in 0..steps {
            let (a, b) = (direction(i), direction(i + 1));
            let radial = (a + b).normalize();
            for pair in section.windows(2) {
                let ((r, z), (s, w)) = (pair[0], pair[1]);
                let normal = (radial * (z - w)).extend(s - r).normalize();
                self.quad(
                    [
                        (centre + a * r).extend(z),
                        (centre + a * s).extend(w),
                        (centre + b * s).extend(w),
                        (centre + b * r).extend(z),
                    ],
                    normal,
                    material,
                );
            }
        }
    }

    fn ring(&mut self, inner: f32, outer: f32, top: f32, material: f32) {
        let edge = ((outer - inner) * 0.22).min(1.1);
        self.arc(
            Vec2::ZERO,
            &[
                (inner, top - 3.0),
                (inner, top - edge),
                (inner + edge, top),
                (outer - edge, top),
                (outer, top - edge),
                (outer, top - 3.0),
            ],
            material,
            0.0,
            TAU,
            160,
        );
    }

    // Fan the slate out to a square. The corners coincide with segment
    // boundaries, so the two halves of the floor share a straight seam.
    fn floor(&mut self) {
        let half = self.axis.abs() / self.scale;
        let ray = |i: u32| Vec2::from_angle(TAU * (i % 160) as f32 / 160.0);
        let outside = |d: Vec2| (d * (half / d.abs().max_element())).extend(0.0);
        for i in 0..160 {
            let (a, b) = (ray(i), ray(i + 1));
            self.quad(
                [
                    (a * 151.0).extend(0.0),
                    outside(a),
                    outside(b),
                    (b * 151.0).extend(0.0),
                ],
                Vec3::Z,
                SLATE,
            );
        }
        for sign in [-1.0, 1.0] {
            let y = sign * half;
            let far = y * 10.0;
            self.quad(
                [
                    vec3(-half, y, 0.0),
                    vec3(half, y, 0.0),
                    vec3(half, far, 0.0),
                    vec3(-half, far, 0.0),
                ],
                Vec3::Z,
                SLATE,
            );
        }
        self.quad(
            [
                vec3(-half, -half, -27.0),
                vec3(half, -half, -27.0),
                vec3(half, half, -27.0),
                vec3(-half, half, -27.0),
            ],
            Vec3::Z,
            ENAMEL,
        );
        self.arc(
            Vec2::ZERO,
            &[(146.0, -27.0), (146.0, -3.0), (151.0, 0.0)],
            SLATE,
            0.0,
            TAU,
            160,
        );
    }

    fn lens(&mut self, centre: Vec2, radius: f32, base: f32) {
        self.arc(
            centre,
            &[
                (radius, base),
                (radius + 1.0, base + 1.5),
                (radius + 3.0, base),
                (radius + 3.5, base - 4.0),
            ],
            BRASS,
            0.0,
            TAU,
            48,
        );
        let profile = |i: u32| {
            let (s, c) = (FRAC_PI_2 * i as f32 / 10.0).sin_cos();
            (radius * s, base + radius * 0.58 * c)
        };
        for i in 0..10 {
            self.arc(centre, &[profile(i), profile(i + 1)], GLASS, 0.0, TAU, 48);
        }
    }

    fn bezel(&mut self) {
        self.floor();
        self.ring(138.0, 146.0, -0.4, BRASS);
        self.ring(130.0, 137.0, -3.6, BRONZE);
        self.ring(112.0, 129.0, -2.0, ENAMEL);
        self.ring(109.0, 112.0, -1.4, GOLD);
        self.ring(86.0, 97.0, -10.0, BRONZE);
        self.ring(82.0, 86.0, -8.5, BRASS);

        for i in 0..180 {
            let major = i % 5 == 0;
            let start = TAU * i as f32 / 180.0;
            let length = if major { 12.0 } else { 5.0 };
            let sweep = if major { 0.014 } else { 0.007 };
            self.arc(
                Vec2::ZERO,
                &[(126.0 - length, -1.65), (126.0, -1.65)],
                GOLD,
                start,
                sweep,
                1,
            );
        }
        for i in 0..72 {
            let a = TAU * i as f32 / 72.0;
            self.arc(
                Vec2::ZERO,
                &[
                    (94.0, -10.0),
                    (101.0, -10.0),
                    (102.0, -11.0),
                    (102.0, -17.0),
                ],
                BRASS,
                a,
                0.044,
                2,
            );
        }
        for i in 0..12 {
            let ray = Vec2::from_angle(TAU * i as f32 / 12.0 + 0.07);
            self.arc(
                ray * 133.5,
                &[(0.0, -1.4), (2.2, -1.4), (3.0, -3.5)],
                SILVER,
                0.0,
                TAU,
                12,
            );
        }
    }

    fn sun(&mut self) {
        self.ring(60.0, 63.5, -16.0, GOLD);
        self.ring(29.0, 41.0, -12.0, BRASS);
        for i in 0..12 {
            let a = TAU * i as f32 / 12.0 + 0.07;
            let ray = Vec2::from_angle(a);
            let side = ray.perp() * 5.0;
            let root = (ray * 26.0).extend(-6.0);
            let tip = (ray * if i % 3 == 0 { 108.0 } else { 76.0 }).extend(-4.0);
            let ridge = (ray * 44.0).extend(-2.0);
            for sign in [-1.0, 1.0] {
                let wing = (ray * 42.0 + sign * side).extend(-7.0);
                let n = (sign * side).extend(5.0).normalize();
                self.quad(
                    [root, wing, tip, ridge],
                    n,
                    if i % 3 == 0 { GOLD } else { BRASS },
                );
            }
        }
        for (angle, r, size) in [
            (-0.43, 79.0, 10.0),
            (1.31, 91.0, 6.0),
            (2.92, 78.0, 12.0),
            (4.25, 90.0, 6.0),
        ] {
            self.lens(Vec2::from_angle(angle) * r, size, -9.0);
        }
        self.lens(Vec2::ZERO, 27.0, -16.5);
    }

    // A bright crescent on a midnight blue dial, surrounded by smaller
    // moons. The terminator moves across each disc with its orbital phase.
    fn moon(&mut self) {
        self.ring(47.0, 50.0, -9.0, BRASS);
        self.ring(53.0, 54.0, -13.0, GOLD);
        self.arc(
            Vec2::ZERO,
            &[(0.0, -12.0), (47.0, -12.0)],
            ENAMEL,
            0.0,
            TAU,
            96,
        );
        self.phase(Vec2::ZERO, 39.0, 0.34);
        self.lens(Vec2::new(16.0, 9.0), 8.0, -8.0);
        for i in 0..12 {
            let angle = TAU * i as f32 / 12.0;
            let centre = Vec2::from_angle(angle) * 68.0;
            self.arc(centre, &[(0.0, -10.5), (10.0, -10.5)], ENAMEL, 0.0, TAU, 32);
            self.arc(
                centre,
                &[(10.0, -10.5), (11.0, -9.0), (12.5, -11.0)],
                BRASS,
                0.0,
                TAU,
                32,
            );
            self.phase(centre, 9.0, angle.sin());
        }
    }

    fn phase(&mut self, centre: Vec2, radius: f32, phase: f32) {
        let edge = |i: u32| {
            let (y, x) = (FRAC_PI_2 * (i as f32 / 16.0 - 1.0)).sin_cos();
            let point = |side: f32| {
                (centre + Vec2::from_angle(-0.42).rotate(Vec2::new(side * x, y)) * radius)
                    .extend(-8.0)
            };
            (point(-1.0), point(-phase))
        };
        for i in 0..32 {
            let (a, b) = edge(i);
            let (c, d) = edge(i + 1);
            self.quad([a, b, d, c], Vec3::Z, SILVER);
        }
    }
}

pub(super) fn instruments() -> Vec<Vertex> {
    let mut dial = Dial {
        vertices: Vec::new(),
        axis: -488.0,
        scale: 1.0,
    };
    dial.bezel();
    dial.sun();
    dial.axis = 476.0;
    dial.scale = 0.77;
    dial.bezel();
    dial.moon();
    dial.vertices
}
