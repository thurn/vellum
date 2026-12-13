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
}

struct Table {
    vertices: Vec<Vertex>,
    side: f32,
}

impl Table {
    fn quad(&mut self, points: [Vec3; 4], normals: [Vec3; 4], material: f32) {
        let vertices = std::array::from_fn::<_, 4, _>(|i| Vertex {
            position: points[i].to_array(),
            normal: normals[i].to_array(),
            surface: [material, self.side],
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
            (30., 46.),
            (35., 53.),
            (39., 64.),
            (45., 79.),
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
        table.sight();
    }
    table.vertices
}
