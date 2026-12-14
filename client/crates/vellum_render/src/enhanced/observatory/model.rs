//! The dial, train and balance below one flat crystal. Heights are measured
//! from the underside of the crystal. Only the crystal touches the cards.
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use glam::{Vec3, vec3};

// The material numbers match the finishes in observatory.wgsl.
const DIAL: f32 = 0.;
const BRASS: f32 = 1.;
const GOLD: f32 = 2.;
const BRONZE: f32 = 3.;
const STEEL: f32 = 4.;
const RUBY: f32 = 5.;
const BED: f32 = 6.;
const INDEX: f32 = 7.;
const GLASS: f32 = 8.;
const CASE: f32 = 520.;
const OPENING: f32 = 186.;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub(super) struct Vertex {
    position: [f32; 3],
    normal: [f32; 3],
    // The finish and the fraction of the balance's swing at this vertex.
    surface: [f32; 2],
    // The bearing's coordinates and the signed ratio to the driving wheel.
    joint: [f32; 3],
}

#[derive(Default)]
struct Movement {
    vertices: Vec<Vertex>,
    joint: [f32; 3],
    swing: f32,
}

fn ray(angle: f32) -> Vec3 {
    let (s, c) = angle.sin_cos();
    vec3(c, s, 0.)
}

impl Movement {
    fn quad(&mut self, points: [Vec3; 4], normals: [Vec3; 4], finish: f32) {
        let vertices = std::array::from_fn::<_, 4, _>(|i| Vertex {
            position: points[i].to_array(),
            normal: normals[i].to_array(),
            surface: [finish, self.swing],
            joint: self.joint,
        });
        self.vertices
            .extend([0, 1, 2, 0, 2, 3].map(|i| vertices[i]));
    }

    fn panel(&mut self, left: f32, right: f32, low: f32, high: f32, z: f32, finish: f32) {
        self.quad(
            [
                vec3(left, low, z),
                vec3(right, low, z),
                vec3(right, high, z),
                vec3(left, high, z),
            ],
            [Vec3::Z; 4],
            finish,
        );
    }

    // Revolve a section from its outer edge inward. Each entry names the
    // radius, height and material of the strip leading to the next entry.
    fn turn(&mut self, center: Vec3, steps: i32, section: &[(f32, f32, f32)]) {
        let direction = |i: i32| ray(i as f32 * TAU / steps as f32);
        for i in 0..steps {
            let a = direction(i);
            let b = direction(i + 1);
            for pair in section.windows(2) {
                let (r, z, finish) = pair[0];
                let (q, h, _) = pair[1];
                let at = |u: Vec3, radius: f32, height: f32| center + u * radius + Vec3::Z * height;
                let normal = |u: Vec3| (u * (h - z) + Vec3::Z * (r - q)).normalize();
                self.quad(
                    [at(a, r, z), at(b, r, z), at(b, q, h), at(a, q, h)],
                    [normal(a), normal(b), normal(b), normal(a)],
                    finish,
                );
            }
        }
    }

    // A milled bar with tapered ends, a raised centre and two bright bevels.
    fn bridge(&mut self, a: Vec3, b: Vec3, widths: [f32; 2], finish: f32) {
        let side = (b - a).cross(Vec3::Z).normalize();
        let profile = [
            (-1., -3.5, BRONZE),
            (-1., -0.9, GOLD),
            (-0.76, 0., finish),
            (0.76, 0., GOLD),
            (1., -0.9, BRONZE),
            (1., -3.5, BRONZE),
        ];
        for pair in profile.windows(2) {
            let point = |base: Vec3, width: f32, i: usize| {
                base + side * (width * pair[i].0) + Vec3::Z * pair[i].1
            };
            let p = point(a, widths[0], 0);
            let q = point(a, widths[0], 1);
            let r = point(b, widths[1], 1);
            let n = (q - p).cross(r - p).normalize();
            self.quad([p, q, r, point(b, widths[1], 0)], [n; 4], pair[0].2);
        }
    }

    fn screw(&mut self, p: Vec3, r: f32, angle: f32) {
        self.turn(
            p,
            16,
            &[
                (r, -1.5, BRONZE),
                (r, 0., GOLD),
                (r * 0.75, 0.65, STEEL),
                (0., 0.65, STEEL),
            ],
        );
        let u = ray(angle) * r * 0.68;
        let v = Vec3::Z.cross(u) * 0.16;
        let c = p + Vec3::Z * 0.7;
        self.quad(
            [c - u - v, c + u - v, c + u + v, c - u + v],
            [Vec3::Z; 4],
            BED,
        );
    }

    fn jewel(&mut self, p: Vec3) {
        self.turn(
            p,
            48,
            &[
                (15., -13., BRONZE),
                (15., -2., BRASS),
                (13., -0.5, GOLD),
                (12., -0.5, STEEL),
                (10., -0.5, GOLD),
                (8., 0.5, BRONZE),
                (7., 0., RUBY),
                (5., 1.5, RUBY),
                (2., 2.1, RUBY),
                (0., 2.2, RUBY),
            ],
        );
    }

    fn dial(&mut self) {
        self.panel(-1600., 1600., -5000., 5000., -38., BED);
        // Cut the two inspection ports into the plate in geometry so their
        // rims cast shadows on the works. The plate ends behind the bezel.
        self.panel(-1600., 1600., OPENING, 5000., -1., DIAL);
        self.panel(-1600., 1600., -5000., -OPENING, -1., DIAL);
        let edge = |i: i32| ray(PI * i as f32 / 128. - FRAC_PI_2) * OPENING;
        for i in 0..128 {
            let a = edge(i);
            let b = edge(i + 1);
            let at = |s: f32, v: Vec3| vec3(s * (CASE - v.x), v.y, -1.);
            self.quad(
                [at(-1., a), at(1., a), at(1., b), at(-1., b)],
                [Vec3::Z; 4],
                DIAL,
            );
            for side in [-1., 1.] {
                let outer = |v: Vec3| vec3(side * (CASE + v.x), v.y, -1.);
                let end = |v: Vec3| vec3(side * 1600., v.y, -1.);
                self.quad([outer(a), end(a), end(b), outer(b)], [Vec3::Z; 4], DIAL);
            }
        }
        for side in [-1., 1.] {
            let c = Vec3::X * (CASE * side);
            self.turn(
                c,
                256,
                &[
                    (188., -1.3, BRASS),
                    (186., -0.6, GOLD),
                    (185., -0.4, BRONZE),
                    (182., -2., INDEX),
                    (173., -2., GOLD),
                    (172., -1., BRASS),
                    (170., -1., GOLD),
                    (168., -3., BRONZE),
                    (168., -10., BRASS),
                    (166., -12., STEEL),
                    (166., -38., BED),
                ],
            );
            for i in 0..12 {
                let angle = (i as f32 + 0.5) * TAU / 12.;
                self.screw(c + ray(angle) * 177.5 - Vec3::Z * 1.7, 2.8, angle);
            }
        }
    }

    // All three wheels use the same pitch. The pinions start half a pitch
    // ahead, so each tooth on the driving wheel enters a gap on its neighbour.
    fn gear(&mut self, center: Vec3, teeth: i32, arms: i32) {
        let radius = teeth as f32 * 0.74;
        let drive = teeth == 100;
        self.joint = [
            center.x,
            center.y,
            if drive { 1. } else { -100. / teeth as f32 },
        ];
        let pitch = TAU / teeth as f32;
        let phase = if drive { 0. } else { 0.5 };
        let contact = if center.y >= 0. {
            -FRAC_PI_2
        } else {
            FRAC_PI_2
        };
        let direction = |t: f32| ray(contact + (phase + t) * pitch);
        let profile = [
            (-0.5, -1.8),
            (-0.31, -1.8),
            (-0.14, 1.45),
            (0.14, 1.45),
            (0.31, -1.8),
            (0.5, -1.8),
        ];
        for i in 0..teeth {
            for pair in profile.windows(2) {
                let u = direction(i as f32 + pair[0].0);
                let v = direction(i as f32 + pair[1].0);
                let a = center + u * (radius + pair[0].1);
                let b = center + v * (radius + pair[1].1);
                let n = (b - a).cross(Vec3::Z).normalize();
                let down = Vec3::Z * 5.;
                self.quad([a, b, b - down, a - down], [n; 4], BRONZE);
                let c = b - v * 0.6 + Vec3::Z * 0.6;
                let d = a - u * 0.6 + Vec3::Z * 0.6;
                self.quad([a, b, c, d], [(n + Vec3::Z).normalize(); 4], GOLD);
                self.quad(
                    [d, c, center + v * (radius - 4.), center + u * (radius - 4.)],
                    [Vec3::Z; 4],
                    BRASS,
                );
            }
        }
        let inner = radius * 0.78 - 1.;
        self.turn(
            center,
            teeth * 2,
            &[
                (radius - 3., -5., BRASS),
                (radius - 3., 0., GOLD),
                (radius - 4., 1., BRASS),
                (inner + 2., 1., GOLD),
                (inner, 0., BRONZE),
                (inner, -5., BED),
            ],
        );
        for i in 0..arms {
            let angle = i as f32 * TAU / arms as f32;
            let spoke = ray(angle);
            self.bridge(
                center + spoke * 5.,
                center + spoke * (inner + 1.),
                [5., 2.2],
                BRASS,
            );
            if drive {
                // Forks brace the thin wheel at its rim.
                for side in [-1., 1.] {
                    self.bridge(
                        center + spoke * 38.,
                        center + ray(angle + side * 0.21) * (inner + 1.),
                        [2., 3.],
                        BRASS,
                    );
                }
                self.screw(center + spoke * (inner + 6.) + Vec3::Z, 2.3, angle);
            }
        }
        self.turn(
            center,
            48,
            &[
                (11., -6., BRASS),
                (11., 1., GOLD),
                (8., 2., STEEL),
                (0., 2., BED),
            ],
        );
        self.joint = [0.; 3];
    }

    // A lower bearing fixed to the back plate supports each wheel's staff.
    fn bearing(&mut self, center: Vec3) {
        self.turn(
            center,
            48,
            &[
                (19., -38. - center.z, BRONZE),
                (19., -10., BRASS),
                (17., -8., STEEL),
                (5., -8., BRASS),
                (5., 0., BED),
            ],
        );
    }

    fn train(&mut self) {
        let c = vec3(-464., 0., -21.);
        self.bearing(c);
        self.gear(c, 100, 8);
        for (y, teeth) in [(92.5, 25), (-111., 50)] {
            let axis = c + Vec3::Y * y;
            self.turn(axis, 24, &[(4., -17., BRONZE), (4., 3., BED)]);
            self.gear(axis, teeth, 5);
            self.screw(axis + Vec3::Z * 3., 6., y);
        }
        let pivot = c + Vec3::Z * 15.;
        for sign in [-1., 1.] {
            let end = pivot + vec3(-89., sign * 182., 0.);
            self.bridge(pivot, end, [8., 19.], STEEL);
        }
        self.jewel(pivot);
    }

    fn balance(&mut self) {
        let c = vec3(466., 0., -24.);
        self.bearing(c);
        self.joint = [c.x, c.y, 0.];
        self.swing = 1.;
        self.turn(
            c,
            192,
            &[
                (95., -5., BRONZE),
                (95., 0., GOLD),
                (93., 2., BRASS),
                (88., 2., STEEL),
                (85., 2., GOLD),
                (83., 0., BRONZE),
                (83., -4., BED),
            ],
        );
        for i in 0..16 {
            let angle = TAU * i as f32 / 16.;
            let u = ray(angle);
            self.screw(c + u * 90. + Vec3::Z * 2., 2.8, angle);
            if i % 4 == 0 {
                self.bridge(c + u * 4., c + u * 84., [7., 3.], BRASS);
            }
        }
        self.turn(
            c,
            48,
            &[(12., -5., GOLD), (12., 12., STEEL), (0., 12., BED)],
        );
        // The outer stud stays fixed to the plate. The inner end turns
        // with the staff, distributing that deflection over the coils.
        for i in 0..512 {
            let last = self.vertices.len();
            let at = |k: i32, r: f32| {
                let t = k as f32 / 512.;
                c + Vec3::Z * 9. + ray(t * TAU * 5. + FRAC_PI_2) * (10. + 62. * t + r)
            };
            self.quad(
                [at(i, -0.8), at(i, 0.8), at(i + 1, 0.8), at(i + 1, -0.8)],
                [Vec3::Z; 4],
                STEEL,
            );
            for (v, k) in self.vertices[last..]
                .iter_mut()
                .zip([i, i, i + 1, i, i + 1, i + 1])
            {
                v.surface[1] = 1. - k as f32 / 512.;
            }
        }
        self.swing = 0.;
        self.joint = [0.; 3];
        let pivot = c + Vec3::Z * 18.;
        self.bridge(pivot, pivot + Vec3::X * 230., [10., 26.], BRASS);
        let stud = pivot + Vec3::Y * 72.;
        self.bridge(stud, stud + vec3(78., 110., 0.), [5., 13.], STEEL);
        self.turn(stud, 16, &[(3., -10., GOLD), (3., 0., BED)]);
        self.screw(stud, 6., 0.2);
        self.jewel(pivot);
    }
}

pub(super) fn instruments() -> Vec<Vertex> {
    let mut m = Movement::default();
    // The first quad is drawn last and never casts into the shadow map.
    m.panel(-1600., 1600., -5000., 5000., 0., GLASS);
    m.dial();
    m.train();
    m.balance();
    m.vertices
}
