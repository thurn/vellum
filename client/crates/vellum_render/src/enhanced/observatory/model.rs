//! A continuous slate slab and the two ends of a transit instrument.
//! Each sight faces inwards. Its local x increases towards the edge of the screen.
use std::f32::consts::TAU;

use glam::{Vec3, vec3};

const SLATE: f32 = 0.0;
const BRASS: f32 = 1.0;
const BRONZE: f32 = 2.0;
const ENAMEL: f32 = 3.0;
const GLASS: f32 = 4.0;
const GOLD: f32 = 5.0;

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub(super) struct Vertex {
    position: [f32; 3],
    normal: [f32; 3],
    // Material and side of the table.
    surface: [f32; 2],
    // Pivot in the plane and angular speed relative to the large wheel.
    joint: [f32; 3],
}

struct Table {
    vertices: Vec<Vertex>,
    side: f32,
    joint: [f32; 3],
}

impl Table {
    fn quad(&mut self, points: [Vec3; 4], normals: [Vec3; 4], material: f32) {
        let vertices = std::array::from_fn::<_, 4, _>(|i| Vertex {
            position: points[i].to_array(),
            normal: normals[i].to_array(),
            surface: [material, self.side],
            joint: self.joint,
        });
        self.vertices
            .extend([0, 1, 2, 0, 2, 3].map(|i| vertices[i]));
    }

    // Sweep the stepped stone and its metal trim along a pair of curved shoulders.
    fn shoulder(&mut self, end: f32) {
        let section = [
            (-11.0, 0.0, ENAMEL),
            (-11.0, 2.0, BRONZE),
            (-9.0, 3.2, BRASS),
            (-7.0, 3.2, ENAMEL),
            (-6.0, 5.0, ENAMEL),
            (-3.0, 7.5, ENAMEL),
            (1.0, 7.5, GOLD),
            (1.8, 7.5, ENAMEL),
            (4.0, 7.5, BRONZE),
            (4.0, 9.0, GOLD),
            (5.4, 10.0, BRASS),
            (8.5, 10.0, BRONZE),
            (9.5, 9.0, ENAMEL),
            (12.0, 9.0, ENAMEL),
            (14.0, 12.0, ENAMEL),
            (24.0, 12.0, BRASS),
            (25.0, 12.0, ENAMEL),
            (28.0, 12.0, ENAMEL),
            (30.0, 14.0, ENAMEL),
            (100.0, 14.0, ENAMEL),
        ];
        let outline = [
            (0., 0.),
            (0., 15.),
            (5., 25.),
            (17., 30.),
            (22., 42.),
            (47., 46.),
            (52., 53.),
            (54., 64.),
            (56., 79.),
            (64., 104.),
            (90., 120.),
        ];
        for path in outline.windows(2) {
            for step in section.windows(2) {
                let point =
                    |i: usize, j: usize| vec3(path[i].0 + step[j].0, end * path[i].1, step[j].1);
                let a = point(0, 0);
                let b = point(0, 1);
                let c = point(1, 1);
                let normal = (b - a).cross(c - a).normalize() * end;
                self.quad([a, b, c, point(1, 0)], [normal; 4], step[0].2);
            }
        }
    }

    // Recess the train in a brass-lined slot. The slate shader cuts the
    // same capsule out of the slab, leaving a flush lip around the opening.
    fn gearbox(&mut self, end: f32) {
        let section = [
            (42., 0.25, BRONZE),
            (41., 0.4, GOLD),
            (39., 0.4, BRASS),
            (37., -1., BRONZE),
            (37., -17., ENAMEL),
            (0., -17., ENAMEL),
        ];
        for i in 0..66 {
            let radial = |k: i32| {
                let top = k > 32;
                let angle = (k - i32::from(top)) as f32 * TAU / 64.;
                let center = vec3(-7., end * if top { 82. } else { 130. }, 0.);
                (center, vec3(angle.cos(), end * angle.sin(), 0.))
            };
            let (a, u) = radial(i);
            let (b, v) = radial((i + 1) % 66);
            for pair in section.windows(2) {
                let (r, z, material) = pair[0];
                let (q, h, _) = pair[1];
                let normal = |d: Vec3| (d * (h - z) + Vec3::Z * (r - q)).normalize();
                let at = |p: Vec3, d: Vec3, radius, height| p + d * radius + Vec3::Z * height;
                self.quad(
                    [
                        at(a, u, r, z),
                        at(b, v, r, z),
                        at(b, v, q, h),
                        at(a, u, q, h),
                    ],
                    [normal(u), normal(v), normal(v), normal(u)],
                    material,
                );
            }
        }
        self.bridge(end);
        self.wheel(end * 82., 32, end);
        self.wheel(end * 130., 16, -2. * end);
        self.joint = [0.; 3];
    }

    // A tapered bridge carries the wheel bearing back to the telescope.
    // Its underside clears the teeth even as the wheels advance.
    fn bridge(&mut self, end: f32) {
        let sections = [
            (14., 15., 8.),
            (29., 11., 7.),
            (43., 10., 7.),
            (48., 6., 6.),
            (71., 4., 5.),
            (77., 8., 5.),
            (85., 8., 5.),
            (90., 3., 4.),
        ];
        let profile = [
            (-1., -4., BRONZE),
            (-1., -1., GOLD),
            (-0.75, 0., BRASS),
            (-0.36, 0., ENAMEL),
            (0.36, 0., BRASS),
            (0.75, 0., GOLD),
            (1., -1., BRONZE),
            (1., -4., BRONZE),
            (-1., -4., BRONZE),
        ];
        for path in sections.windows(2) {
            for step in profile.windows(2) {
                let point = |i: usize, j: usize| {
                    vec3(
                        -7. + path[i].1 * step[j].0,
                        end * path[i].0,
                        path[i].2 + step[j].1,
                    )
                };
                let a = point(0, 0);
                let b = point(0, 1);
                let c = point(1, 1);
                let n = (b - a).cross(c - a).normalize() * end;
                self.quad([a, b, c, point(1, 0)], [n; 4], step[0].2);
            }
        }
        let center = vec3(-7., 82. * end, 0.);
        for i in 0..24 {
            let radial = |k: i32| {
                let angle = TAU * k as f32 / 24.;
                vec3(angle.cos(), angle.sin(), 0.)
            };
            let a = radial(i);
            let b = radial(i + 1);
            let section = [
                (3., -5., BRONZE),
                (3., 5., BRASS),
                (7., 5., GOLD),
                (6., 7., BRONZE),
                (4., 7., GLASS),
                (0., 8., GLASS),
            ];
            for step in section.windows(2) {
                let at = |d: Vec3, k: usize| center + d * step[k].0 + Vec3::Z * step[k].1;
                let normal = |d: Vec3| {
                    (d * (step[1].1 - step[0].1) + Vec3::Z * (step[0].0 - step[1].0)).normalize()
                };
                self.quad(
                    [at(a, 0), at(b, 0), at(b, 1), at(a, 1)],
                    [normal(a), normal(b), normal(b), normal(a)],
                    step[0].2,
                );
            }
        }
    }

    fn wheel(&mut self, y: f32, teeth: i32, speed: f32) {
        self.joint = [-7., y, speed];
        let center = vec3(-7., y, -5.);
        let radius = teeth as f32;
        let pitch = TAU / radius;
        // The smaller pinion starts half a tooth ahead so a tip enters a gap.
        let phase = if teeth == 16 { 0.5 } else { 0. };
        let ray = |t: f32| {
            let angle = (t + phase) * pitch;
            vec3(angle.cos(), angle.sin(), 0.)
        };
        for i in 0..teeth {
            let tooth = [
                (-0.5, -2.),
                (-0.30, -2.),
                (-0.16, 1.65),
                (0.16, 1.65),
                (0.30, -2.),
                (0.5, -2.),
            ];
            for pair in tooth.windows(2) {
                let u = ray(i as f32 + pair[0].0);
                let v = ray(i as f32 + pair[1].0);
                let a = center + u * (radius + pair[0].1);
                let b = center + v * (radius + pair[1].1);
                let c = center + v * (radius - 6.);
                let d = center + u * (radius - 6.);
                self.quad(
                    [a, b, c, d],
                    [Vec3::Z; 4],
                    if teeth == 16 { GOLD } else { BRASS },
                );
                for (from, to) in [(a, b), (c, d)] {
                    let down = Vec3::Z * 5.;
                    let normal = (to - from).cross(Vec3::Z).normalize();
                    self.quad([from, to, to - down, from - down], [normal; 4], BRONZE);
                }
                let inset = |dir: Vec3| center + dir * (radius - 4.) + Vec3::Z * 0.2;
                self.quad(
                    [inset(u), inset(v), inset(v) - v, inset(u) - u],
                    [Vec3::Z; 4],
                    GOLD,
                );
            }
            let u = ray(i as f32);
            let v = ray((i + 1) as f32);
            let up = Vec3::Z * 1.5;
            self.quad(
                [
                    center + u * 6.,
                    center + v * 6.,
                    center + v * 4. + up,
                    center + u * 4. + up,
                ],
                [u, v, v, u],
                BRASS,
            );
            self.quad(
                [
                    center + up,
                    center + u * 4. + up,
                    center + v * 4. + up,
                    center + up,
                ],
                [Vec3::Z; 4],
                GOLD,
            );
            if i % 4 == 0 {
                let across = Vec3::Z.cross(u) * 1.7;
                let tip = center + u * (radius - 5.);
                let hub = center + u * 4.;
                self.quad(
                    [hub - across, tip - across, tip + across, hub + across],
                    [Vec3::Z; 4],
                    GOLD,
                );
                for sign in [-1., 1.] {
                    let side = across * sign;
                    let down = Vec3::Z * 4.;
                    self.quad(
                        [hub + side, tip + side, tip + side - down, hub + side - down],
                        [side.normalize(); 4],
                        BRONZE,
                    );
                }
            }
        }
    }

    fn sight(&mut self) {
        // Revolve the bezel around an inclined axis. The last lip turns back
        // towards the glass, leaving a narrow shadow around its perimeter.
        let origin = vec3(6., -9., 14.);
        let axis = vec3(-0.8, 0., 0.6);
        let radial = |angle: f32| Vec3::Y * angle.cos() + vec3(0.6, 0., 0.8) * angle.sin();
        let bezel = [
            (-14., 18., BRONZE),
            (-9., 22., BRASS),
            (-6., 22., GOLD),
            (-4., 20., ENAMEL),
            (3., 20., BRASS),
            (4., 21., GOLD),
            (5., 21., BRASS),
            (7., 19., BRONZE),
            (9., 19., BRASS),
            (12., 17., GOLD),
            (12., 15., BRONZE),
            (10., 14., ENAMEL),
            (10., 13., GOLD),
            (11., 12., BRONZE),
            (9., 11., BRONZE),
        ];
        for i in 0..64 {
            let a = radial(TAU * i as f32 / 64.);
            let b = radial(TAU * (i + 1) as f32 / 64.);
            for step in bezel.windows(2) {
                let (s, r, material) = step[0];
                let (t, q, _) = step[1];
                let face = |d: Vec3| (d * (t - s) - axis * (q - r)).normalize();
                let p = origin + axis * s;
                let next = origin + axis * t;
                self.quad(
                    [p + a * r, p + b * r, next + b * q, next + a * q],
                    [face(a), face(b), face(b), face(a)],
                    material,
                );
            }
            // Spherical cap with smooth normals for the reflection of the dome.
            let centre = origin - axis * 5.;
            for j in 0..8 {
                let n = |d: Vec3, k: i32| {
                    let angle = k as f32 * 0.09;
                    axis * angle.cos() + d * angle.sin()
                };
                let normals = [n(a, j), n(b, j), n(b, j + 1), n(a, j + 1)];
                self.quad(normals.map(|dir| centre + dir * 19.), normals, GLASS);
            }
        }
    }
}

pub(super) fn instruments() -> Vec<Vertex> {
    let mut table = Table {
        vertices: Vec::new(),
        side: 0.,
        joint: [0.; 3],
    };
    table.quad(
        [
            vec3(-1200., -5000., 0.),
            vec3(1200., -5000., 0.),
            vec3(1200., 5000., 0.),
            vec3(-1200., 5000., 0.),
        ],
        [Vec3::Z; 4],
        SLATE,
    );
    for side in [-1., 1.] {
        table.side = side;
        table.shoulder(-1.);
        table.shoulder(1.);
        for end in [-1., 1.] {
            table.gearbox(end);
        }
        // The telescope pivots in the vertical plane about its bearing.
        table.joint = [6., 14., 0.];
        table.sight();
        table.joint = [0.; 3];
    }
    table.vertices
}
