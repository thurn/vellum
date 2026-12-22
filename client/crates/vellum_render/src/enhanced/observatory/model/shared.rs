//! Shared-deck (Dandân) clockwork layout: a tall vertical bay on the shared-pile
//! side holding a meshed three-platter gear column (library, graveyard and exile),
//! paired with a symmetric twin-satellite balance escapement on the opposite side.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use glam::{Vec3, vec3};

use super::{
    AMETHYST, AXLE, BAY_CORNER, BED, BRASS, BRONZE, CLOCK, Cradle, DIAL, GOLD, HALF_HEIGHT, LEAF,
    LIP, MODULE, Movement, PINION, PLATTER, RADIUS, RIGHT_SATELLITE, SATELLITE, SATELLITE_RADIUS,
    SMALL, STEEL, WHEEL, ray,
};

impl Movement {
    pub(super) fn shared_instruments(&mut self, cradle: Cradle) {
        let shared_side = if cradle.left { -1. } else { 1. };
        let other_side = -shared_side;
        self.shared_deck(cradle.bay_half(), cradle.left);
        self.shared_leaf(shared_side, cradle.bay_half(), cradle.rack_line());
        self.leaf(other_side);
        self.shared_column(shared_side, cradle);
        self.shared_balance(other_side);
    }

    // Solid steel deck framing the tall vertical bay on the shared side and the
    // compact balance bay on the opposite side. The upper-left cutout is omitted
    // so the tall shared column never crowds it on compact landscape screens.
    fn shared_deck(&mut self, bay_half: f32, left: bool) {
        self.slide = 0.;
        self.panel(-1600., 1600., bay_half, 5000., -1., DIAL);
        self.panel(-1600., 1600., -5000., -bay_half, -1., DIAL);
        self.panel(-316., 316., -bay_half, bay_half, -1., DIAL);
        let (a, b) = if left { (316., 1600.) } else { (-1600., -316.) };
        self.panel(a, b, HALF_HEIGHT, bay_half, -1., DIAL);
        self.panel(a, b, -bay_half, -HALF_HEIGHT, -1., DIAL);
    }

    // A tall vertical stadium leaf whose straight front runs parallel to the shared
    // pile column and curves into the top and bottom rails with quarter-circle arches.
    fn shared_leaf(&mut self, side: f32, bay_half: f32, rack_line: f32) {
        self.slide = 1.;
        let r = BAY_CORNER;
        let straight = (bay_half - r).max(0.);
        let mut points: Vec<(Vec3, Vec3)> = Vec::with_capacity(113);
        let bot_center = vec3(side * (LIP + r), -straight, -1.6);
        for i in 0..=48 {
            let a = -FRAC_PI_2 + i as f32 * FRAC_PI_2 / 48.;
            let d = ray(a);
            let p = bot_center + vec3(-side * d.x, d.y, 0.) * r;
            points.push((p, (bot_center - p) / r));
        }
        for i in 1..16 {
            let t = i as f32 / 16.;
            let y = -straight + 2. * straight * t;
            points.push((vec3(side * LIP, y, -1.6), vec3(side, 0., 0.)));
        }
        let top_center = vec3(side * (LIP + r), straight, -1.6);
        for i in 0..=48 {
            let a = i as f32 * FRAC_PI_2 / 48.;
            let d = ray(a);
            let p = top_center + vec3(-side * d.x, d.y, 0.) * r;
            points.push((p, (top_center - p) / r));
        }
        let trim = [
            (0., 0., GOLD),
            (1.6, 0.4, BRASS),
            (4., 0.4, GOLD),
            (5.5, -1., BRONZE),
            (5.5, -5., STEEL),
            (7., -6., STEEL),
            (7., -8., BED),
        ];
        for seg in points.windows(2) {
            let (a, na) = seg[0];
            let (b, nb) = seg[1];
            let back = |v: Vec3| vec3(side * 52., v.y, v.z);
            self.quad([back(a), a, b, back(b)], [Vec3::Z; 4], LEAF);
            for pair in trim.windows(2) {
                let at = |v: Vec3, inward: Vec3, (dist, h, _)| v + inward * dist + Vec3::Z * h;
                let p = at(a, na, pair[0]);
                let q = at(b, nb, pair[0]);
                let r_pt = at(b, nb, pair[1]);
                let n = (q - p).cross(r_pt - q).normalize() * -side;
                self.quad([p, q, r_pt, at(a, na, pair[1])], [n; 4], pair[0].2);
            }
        }
        self.rack_at(side, rack_line, bay_half);
        self.slide = 0.;
    }

    // Vertical three-platter gear train on the shared side: the central 64-tooth
    // library cradle meshes directly (or via 16-tooth transfer pinions on tall
    // phone layouts) with 36-tooth graveyard and exile wheels above and below it.
    fn shared_column(&mut self, side: f32, cradle: Cradle) {
        let c = vec3(side * cradle.axle(), 0., -21.);
        let sat_y = cradle.satellite_y();
        let pinion_y = sat_y + SATELLITE_RADIUS + SMALL;
        let bay_half = cradle.bay_half();

        // Steel spine bridges behind the platters link the three shared-pile bearings.
        for sign in [-1., 1.] {
            self.bridge(
                c + Vec3::Z * -3.,
                c + vec3(0., sign * sat_y, -3.),
                [7., 5.],
                STEEL,
            );
            self.screw(
                c + vec3(-side * 42., sign * (sat_y * 0.5), -14.),
                3.2,
                sign * 0.6,
            );
        }

        // Central shared library wheel and golden brass platter with twin amethysts.
        self.bearing(c);
        self.gear_meshed(c, WHEEL, 0, !cradle.linked, -FRAC_PI_2);
        self.library_platter(c);

        // Upper graveyard (steel-trimmed) and lower exile (bronze-trimmed) wheels & platters.
        for sign in [-1., 1.] {
            let s = c + Vec3::Y * (sign * sat_y);
            self.bearing(s);
            let contact = if sign > 0. { -FRAC_PI_2 } else { FRAC_PI_2 };
            self.gear_meshed(s, SATELLITE, 0, false, contact);
            self.satellite_platter(s, sign > 0.);
            if cradle.linked {
                let mid = c + Vec3::Y * (sign * (RADIUS + SMALL));
                self.turn(mid, 24, &[(4., -17., BRONZE), (4., 3., BED)]);
                self.gear_meshed(mid, PINION, 5, true, contact);
                self.screw(mid + Vec3::Z * 3., 5.5, sign * 0.7);
            }
            let outer = c + Vec3::Y * (sign * pinion_y);
            self.turn(outer, 24, &[(4., -17., BRONZE), (4., 3., BED)]);
            self.gear_meshed(outer, PINION, 5, true, contact);
            self.screw(outer + Vec3::Z * 3., 6., sign * 0.7);
            let rail_y = sign * (bay_half - 2.);
            self.panel(
                side * 314.,
                side * 720.,
                rail_y - 2.,
                rail_y + 2.,
                -12.,
                BRONZE,
            );
            self.panel(
                side * 314.,
                side * 720.,
                rail_y - 0.8,
                rail_y + 0.8,
                -11.,
                BRASS,
            );
        }
    }

    fn library_platter(&mut self, c: Vec3) {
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

    fn satellite_platter(&mut self, s: Vec3, graveyard: bool) {
        self.joint = [s.x, s.y, 0., 0.];
        let top = PLATTER - s.z;
        let body = if graveyard { STEEL } else { BRONZE };
        self.turn(
            s,
            64,
            &[
                (21.5, -5., BRONZE),
                (21.5, top - 0.8, GOLD),
                (20.2, top, BRASS),
                (18.6, top, GOLD),
                (17.4, top - 0.5, body),
                (11.5, top - 0.5, GOLD),
                (10.7, top - 0.5, body),
                (0., top - 0.5, body),
            ],
        );
        let sign = if graveyard { 1. } else { -1. };
        self.turn(
            s + vec3(0., sign * 19.4, top),
            16,
            &[
                (2.0, -1., GOLD),
                (2.0, 0.2, GOLD),
                (1.4, 0.7, AMETHYST),
                (0., 1.0, AMETHYST),
            ],
        );
        self.joint = [0.; 4];
    }

    // Symmetric opposing balance escapement on the non-shared side: a concentric
    // clock wheel with twin 24-tooth inward satellites, mirrored bridges toward
    // both players, and a brass pointer bridge aimed along the centre seam.
    fn shared_balance(&mut self, side: f32) {
        let c = vec3(side * AXLE, 0., -21.);
        self.bearing(c);
        self.gear(c, WHEEL, 0);
        self.gear(c, CLOCK, 5);

        // Two 24-tooth inward satellites meshed 7 teeth above and below the seam.
        let dist = (WHEEL + RIGHT_SATELLITE) as f32 * MODULE * 0.5;
        let alpha = 7. * TAU / WHEEL as f32;
        for sign in [-1., 1.] {
            let angle = if side > 0. {
                PI - sign * alpha
            } else {
                sign * alpha
            };
            let offset = ray(angle) * dist;
            let sat = c + offset;
            self.bearing(sat);
            self.gear_meshed(sat, RIGHT_SATELLITE, 5, true, angle + PI);
            self.screw(sat + Vec3::Z * 3., 5.2, sign * 0.5);
        }

        let pivot = c + Vec3::Z * 8.;
        for sign in [-1., 1.] {
            self.bridge(
                pivot,
                pivot + vec3(side * 78., sign * 44., 0.),
                [5.5, 11.],
                STEEL,
            );
        }
        self.bridge(pivot, pivot + vec3(-side * 62., 0., 0.), [5., 2.4], BRASS);
        self.pinions(side, c, true);
        self.jewel(side);
    }
}
