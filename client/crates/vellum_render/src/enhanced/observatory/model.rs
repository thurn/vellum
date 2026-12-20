//! Sliding steel leaves on toothed racks. The fixed deck hides their inner
//! ends. The clear coat is at zero and the gears sit below the leaves.
use std::f32::consts::{FRAC_PI_2, PI, TAU};

use glam::{Vec3, vec3};

// The material numbers match the finishes in observatory.wgsl.
const DIAL: f32 = 0.;
const BRASS: f32 = 1.;
const GOLD: f32 = 2.;
const BRONZE: f32 = 3.;
const STEEL: f32 = 4.;
const AMETHYST: f32 = 5.;
const BED: f32 = 6.;
const LEAF: f32 = 7.;
const GLASS: f32 = 8.;
pub(super) const POCKET: f32 = 462.;
pub(super) const LIP: f32 = 360.;
pub(super) const HALF_HEIGHT: f32 = 80.;
use kit_frame::frame::CLOCKWORK_AXLE as AXLE;
const WHEEL: i32 = 64;
const PINION: i32 = 16;
const CLOCK: i32 = 44;
const IDLER: i32 = 32;
const CROWN: i32 = 60;
const TRANSFER: i32 = 24;
const OUTER: i32 = 36;
const MODULE: f32 = 1.48;
const PITCH: f32 = MODULE * PI;
const RADIUS: f32 = WHEEL as f32 * MODULE / 2.;
const SMALL: f32 = PINION as f32 * MODULE / 2.;
/// The height of the cradle's platter, which a shared library stands over.
pub(super) const PLATTER: f32 = -19.2;

/// The wheel made for a shared library: whether it turns on the table's left side or its right,
/// and how many rack teeth outward of the usual axle, so that its platter lies under
/// the library pile. A whole number of teeth keeps the pinions meshed with the rack.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Cradle {
    left: bool,
    teeth: i32,
}

impl Cradle {
    /// The cradle under a library at `x` across the table, in model units.
    pub(super) fn under(x: f32) -> Self {
        // The wheel keeps clear of the leaf's arch inward and of the rack's end outward.
        let teeth = ((x.abs() - AXLE) / PITCH).round().clamp(-12., 30.);
        Self {
            left: x < 0.,
            teeth: teeth as i32,
        }
    }

    fn axle(self) -> f32 {
        AXLE + self.teeth as f32 * PITCH
    }
}

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub(super) struct Vertex {
    position: [f32; 3],
    normal: [f32; 3],
    // The finish and the fraction of rack travel.
    surface: [f32; 2],
    // The bearing, radians per unit of rack travel and ratio to the clock.
    joint: [f32; 4],
}

#[derive(Default)]
struct Movement {
    vertices: Vec<Vertex>,
    joint: [f32; 4],
    slide: f32,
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
            surface: [finish, self.slide],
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

    // The winding button is set into the underside of the glass. The arch
    // passes below it even at full travel. Its silver index turns with the clock.
    fn jewel(&mut self, side: f32) {
        let p = vec3(side * AXLE, 0., 0.);
        self.joint = [p.x, 0., 0., side];
        self.turn(
            p,
            48,
            &[
                (15., -1.1, STEEL),
                (13., -0.6, BRONZE),
                (12., -0.8, STEEL),
                (9., -0.8, STEEL),
                (8., -0.5, BED),
                (7., -0.9, AMETHYST),
                (5., -0.4, AMETHYST),
                (2., -0.2, AMETHYST),
                (0., -0.1, AMETHYST),
            ],
        );
        self.quad(
            [
                vec3(8., 0., -0.3),
                vec3(11., -2., -0.3),
                vec3(14., 0., -0.3),
                vec3(11., 2., -0.3),
            ]
            .map(|v| p + v),
            [Vec3::Z; 4],
            STEEL,
        );
        self.joint = [0.; 4];
    }

    // A single window on the upper left leaves a solid plate under the
    // opponent's piles on the right. On layouts with piles on the left,
    // a steel shutter slides between the glass and the train.
    fn upper(&mut self) {
        self.slide = 2.;
        let (start, end, depth) = (179., 453., 68.);
        let pt = |x: f32, y, z| vec3(-x, y, z);
        self.panel(-start, 1600., -91., 200., -1., DIAL);
        self.panel(-end, -1600., -91., 200., -1., DIAL);
        let curve = |i: i32| {
            let t = i as f32 / 96.;
            let x = start + (end - start) * t;
            let y = 3. - (depth + 3.) * (PI * t).sin().max(0.).powf(0.55);
            pt(x, y, -1.)
        };
        for i in 0..96 {
            let a = curve(i);
            let b = curve(i + 1);
            let low = |v: Vec3| vec3(v.x, -91., -1.);
            self.quad([low(a), low(b), b, a], [Vec3::Z; 4], DIAL);
            let trim = [
                (0., 0., GOLD),
                (1.6, 0.5, BRASS),
                (3., 0.5, GOLD),
                (4., -0.3, BRONZE),
                (4., -2., STEEL),
                (5., -2.7, BRONZE),
                (5., -3., BED),
            ];
            for pair in trim.windows(2) {
                let step = |j: usize| vec3(0., pair[j].0, pair[j].1);
                let n = (a - b).cross(step(1) - step(0)).normalize();
                self.quad(
                    [a + step(0), b + step(0), b + step(1), a + step(1)],
                    [n; 4],
                    pair[0].2,
                );
            }
        }
        self.slide = 3.;
        self.panel(-POCKET, -780., -89., 100., -4.5, DIAL);
        for (x, w, z, material) in [
            (0., 4., -4., BRASS),
            (1., 1., -3.7, GOLD),
            (7., 0.8, -4., STEEL),
        ] {
            self.panel(-(POCKET + x), -(POCKET + x + w), -89., 100., z, material);
        }
        self.screw(pt(POCKET + 11., -15., -4.), 3.5, 0.7);
        self.slide = 2.;
        // The central wheel drives two smaller pinions. Each reverses
        // the motion again at a wheel near the end of the window.
        let hub = pt(start.midpoint(end), -14., -19.);
        self.bearing(hub);
        self.gear(hub, CROWN, 8);
        let axle = hub + Vec3::Z * 7.;
        for sign in [-1., 1.] {
            let step = Vec3::X * (sign * MODULE * 0.5);
            let pin = hub + step * (CROWN + TRANSFER) as f32;
            let end = pin + step * (TRANSFER + OUTER) as f32;
            for (p, teeth, arms) in [(pin, TRANSFER, 5), (end, OUTER, 6)] {
                self.bearing(p);
                self.gear(p, teeth, arms);
                self.screw(p + Vec3::Z * 3., 6., 0.42 * sign);
            }
            self.bridge(axle, axle + vec3(sign * 59., 36., 0.), [5., 8.], STEEL);
        }
        self.turn(
            axle,
            40,
            &[
                (11., -5., BRONZE),
                (11., 0., GOLD),
                (9., 1., STEEL),
                (7., 1., BRASS),
                (6., 1.5, AMETHYST),
                (4., 3., AMETHYST),
                (0., 3.5, AMETHYST),
            ],
        );
        self.slide = 0.;
    }

    fn deck(&mut self) {
        self.slide = 4.;
        self.panel(-1600., 1600., HALF_HEIGHT, 0., -1., DIAL);
        self.upper();
        self.slide = 0.;
        self.panel(-1600., 1600., -5000., -HALF_HEIGHT, -1., DIAL);
        self.panel(-316., 316., -HALF_HEIGHT, HALF_HEIGHT, -1., DIAL);
    }

    // The back of each leaf stays under the central deck throughout its
    // stroke. A stepped brass lip follows the arch over the wheels.
    fn leaf(&mut self, side: f32) {
        self.slide = 1.;
        let center = vec3(side * (LIP + HALF_HEIGHT), 0., -1.6);
        let edge = |i: i32| {
            let d = ray(i as f32 * PI / 128. - FRAC_PI_2);
            center + vec3(-side * d.x, d.y, 0.) * HALF_HEIGHT
        };
        for i in 0..128 {
            let a = edge(i);
            let b = edge(i + 1);
            let back = |v: Vec3| vec3(side * 52., v.y, v.z);
            self.quad([back(a), a, b, back(b)], [Vec3::Z; 4], LEAF);
            let trim = [
                (0., 0., GOLD),
                (1.6, 0.4, BRASS),
                (4., 0.4, GOLD),
                (5.5, -1., BRONZE),
                (5.5, -5., STEEL),
                (7., -6., STEEL),
                (7., -8., BED),
            ];
            for pair in trim.windows(2) {
                let point = |v: Vec3, (r, h, _)| v + (center - v) * (r / HALF_HEIGHT) + Vec3::Z * h;
                let p = point(a, pair[0]);
                let q = point(b, pair[0]);
                let r = point(b, pair[1]);
                let n = (q - p).cross(r - q).normalize() * -side;
                self.quad([p, q, r, point(a, pair[1])], [n; 4], pair[0].2);
            }
        }
        self.rack(side);
        self.slide = 0.;
    }

    // The upper pinion meshes with the sliding rack. The smooth lower
    // rail guides the other end of the leaf.
    fn rack(&mut self, side: f32) {
        let line = RADIUS + 2. * SMALL;
        let left = AXLE - 68. * PITCH;
        let right = AXLE + 40. * PITCH;
        self.panel(
            side * left,
            side * right,
            line + 1.8,
            HALF_HEIGHT - 2.,
            -21.,
            STEEL,
        );
        self.panel(side * left, side * right, line + 2., line + 3., -20.8, GOLD);
        self.panel(
            side * left,
            side * right,
            -HALF_HEIGHT + 2.,
            -line - 2.,
            -21.,
            STEEL,
        );
        self.panel(
            side * left,
            side * right,
            -line - 4.,
            -line - 3.,
            -20.8,
            GOLD,
        );
        for i in -68..40 {
            let at = |p: f32, y: f32| vec3(side * (AXLE + (i as f32 + p) * PITCH), line + y, -21.);
            let tooth = [
                at(-0.31, 1.8),
                at(-0.14, -1.45),
                at(0.14, -1.45),
                at(0.31, 1.8),
            ];
            self.quad(tooth, [Vec3::Z; 4], BRASS);
            let down = Vec3::Z * 5.;
            for pair in tooth.windows(2) {
                let (a, b) = (pair[0], pair[1]);
                let normal = (b - a).cross(Vec3::Z).normalize() * side;
                self.quad([a, b, b - down, a - down], [normal; 4], BRONZE);
            }
        }
        for sign in [-1., 1.] {
            let foot = vec3(side * 369., sign * (HALF_HEIGHT - 5.), -21.);
            self.turn(foot, 20, &[(3., 0., BRONZE), (3., 19., BED)]);
        }
    }

    fn wheel_race(&mut self, center: Vec3, inner: f32) {
        // The annular gear rides on a fixed race, leaving the clock
        // wheel free to turn on the central staff. The race does not
        // turn, but its brushed finish centres on the staff.
        for i in 0..8 {
            let a = i as f32 * TAU / 8.;
            self.screw(center + ray(a) * (inner + 6.) + Vec3::Z, 2.3, a);
        }
        self.joint = [center.x, center.y, 0., 0.];
        self.turn(
            center,
            160,
            &[
                (RADIUS - 5., -17., BRONZE),
                (RADIUS - 5., -5., STEEL),
                (inner - 1., -5., BRONZE),
                (inner - 1., -17., BED),
            ],
        );
    }

    fn gear_teeth(&mut self, center: Vec3, teeth: i32, radius: f32, reversed: bool) {
        let pitch = TAU / teeth as f32;
        let phase = if reversed { 0.5 } else { 0. };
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
    }

    // All gears share the rack pitch. A tooth on the large wheel faces
    // a gap in each pinion at zero travel.
    fn gear(&mut self, center: Vec3, teeth: i32, arms: i32) {
        let radius = teeth as f32 * MODULE / 2.;
        let reversed = matches!(teeth, PINION | TRANSFER | IDLER);
        let ratio = if reversed { -1. } else { 1. };
        let (rack, clock) = match teeth {
            CLOCK => (0., center.x.signum()),
            CROWN | TRANSFER | OUTER => (ratio / radius, ratio * CROWN as f32 / teeth as f32),
            _ => (ratio / radius, 0.),
        };
        self.joint = [center.x, center.y, rack, clock];
        self.gear_teeth(center, teeth, radius, reversed);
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
        if teeth == WHEEL {
            if arms == 0 {
                self.wheel_race(center, inner);
                return;
            }
            // The winding button turns the steel balance inside the
            // brass rim. The rim stays engaged with the sliding rack.
            self.joint = [center.x, center.y, 0., center.x.signum()];
            self.turn(
                center,
                96,
                &[
                    (inner - 0.5, -4., STEEL),
                    (inner - 0.5, 0.2, GOLD),
                    (inner - 1., 0.6, STEEL),
                    (inner - 2.5, 0.6, GOLD),
                    (inner - 3., 0., BRONZE),
                    (inner - 3., -4., BED),
                ],
            );
        }
        let spoke_end = if teeth == WHEEL {
            inner - 1.5
        } else {
            inner + 1.
        };
        for i in 0..arms {
            let angle = i as f32 * TAU / arms as f32;
            let spoke = ray(angle);
            self.bridge(
                center + spoke * 5.,
                center + spoke * spoke_end,
                [4., 1.8],
                if teeth == WHEEL { STEEL } else { BRASS },
            );
            if teeth == CLOCK {
                // Forks brace the thin wheel at its rim.
                for side in [-1., 1.] {
                    self.bridge(
                        center + spoke * (radius * 0.49),
                        center + ray(angle + side * 0.21) * (inner + 1.),
                        [2., 3.],
                        BRASS,
                    );
                }
            }
        }
        if teeth == PINION {
            self.joint = [0.; 4];
            return;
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
        self.joint = [0.; 4];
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

    fn train(&mut self, side: f32) {
        let c = vec3(side * AXLE, 0., -21.);
        self.bearing(c);
        let pivot = c + Vec3::Z * 8.;
        if side < 0. {
            self.gear(c, WHEEL, 0);
            self.gear(c, CLOCK, 5);
            for sign in [-1., 1.] {
                self.bridge(pivot, pivot + vec3(-86., sign * 43., 0.), [6., 12.], STEEL);
            }
        } else {
            // The open wheel drives an idler towards the centre of the
            // table. A single diagonal bridge supports the winding button.
            self.gear(c, WHEEL, 7);
            let idler = c - Vec3::X * ((WHEEL + IDLER) as f32 * MODULE * 0.5);
            self.bearing(idler);
            self.gear(idler, IDLER, 5);
            self.screw(idler + Vec3::Z * 3., 6., 0.7);
            self.bridge(pivot, pivot + vec3(76., -48., 0.), [6., 13.], BRASS);
        }
        self.pinions(side, c, side < 0.);
        self.jewel(side);
    }

    // On a table whose players share one library, the wheel under it holds
    // a cradle in place of the clock wheel, its bridges and the jewel: a
    // platter for the library pile, with an amethyst at each end of the line
    // between the two players.
    fn cradle(&mut self, side: f32, axle: f32) {
        let c = vec3(side * axle, 0., -21.);
        self.gear(c, WHEEL, 0);
        self.pinions(side, c, true);
        self.joint = [c.x, c.y, 0., 0.];
        let top = PLATTER - c.z;
        self.turn(
            c,
            96,
            &[
                (43., -5., BRONZE),
                (43., top - 0.8, GOLD),
                (41.5, top, BRASS),
                (39., top, GOLD),
                (37.5, top - 0.6, BRASS),
                (30., top - 0.6, GOLD),
                (29., top - 0.6, BRASS),
                (16., top - 0.6, GOLD),
                (15., top - 0.6, BRASS),
                (0., top - 0.6, BRASS),
            ],
        );
        for sign in [-1., 1.] {
            self.turn(
                c + vec3(0., sign * 40.2, top),
                16,
                &[
                    (2.4, -1., GOLD),
                    (2.4, 0.2, GOLD),
                    (1.7, 0.8, AMETHYST),
                    (0., 1.1, AMETHYST),
                ],
            );
        }
        self.joint = [0.; 4];
    }

    // The upper pinion drives the wheel. The lower one follows it
    // on the double bridge and the library cradle.
    fn pinions(&mut self, side: f32, c: Vec3, lower: bool) {
        for sign in [-1., 1.] {
            let y = sign * (HALF_HEIGHT - 2.);
            self.panel(side * 314., side * 720., y - 2., y + 2., -12., BRONZE);
            self.panel(side * 314., side * 720., y - 0.8, y + 0.8, -11., BRASS);
            if sign < 0. && !lower {
                continue;
            }
            let axis = c + Vec3::Y * (sign * (RADIUS + SMALL));
            self.turn(axis, 24, &[(4., -17., BRONZE), (4., 3., BED)]);
            self.gear(axis, PINION, 5);
            self.screw(axis + Vec3::Z * 3., 6., sign * 0.7);
        }
    }
}

/// The table's mesh, with the wheel made for a shared library on its side when there is one.
pub(super) fn instruments(cradle: Option<Cradle>) -> Vec<Vertex> {
    let mut m = Movement::default();
    // The first quad is drawn last and never casts into the shadow map.
    m.panel(-1600., 1600., -5000., 5000., 0., GLASS);
    // The rest goes from the top down: the camera looks down on the table, so the depth test
    // then rejects every hidden fragment before it is shaded. Drawn bottom up, the bed and
    // the gears were shaded across the window and then covered, which added about two screens
    // of fragments to every frame.
    m.deck();
    for side in [-1., 1.] {
        m.leaf(side);
    }
    for side in [-1., 1.] {
        match cradle.filter(|cradle| cradle.left == (side < 0.)) {
            Some(cradle) => m.cradle(side, cradle.axle()),
            None => m.train(side),
        }
    }
    m.panel(-1600., 1600., -5000., 5000., -38., BED);
    m.vertices
}
