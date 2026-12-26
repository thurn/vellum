//! A card thrown onto a mat. Distances are hundredths of a millimeter, velocities
//! are millimeters per second and angles are thousandths of a degree. All clients
//! and the engine compute the same landing from the recorded release.

pub const WIDTH: i32 = 6300;
pub const HEIGHT: i32 = 8800;
pub const GAP: i32 = 1000;
const DX: i32 = WIDTH + GAP;
const DY: i32 = HEIGHT + GAP;
const MAX_SPEED: i64 = 2500;
const FLIP_SPEED: i32 = 500;
const CARRY: i32 = 15;
const TURN: i32 = 360_000;
const SCALE: i64 = 10_000;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Release {
    pub x: i32,
    pub y: i32,
    pub vx: i32,
    pub vy: i32,
    pub yaw: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rest {
    pub x: i32,
    pub y: i32,
    pub yaw: i32,
    pub spin: i32,
}

impl Rest {
    #[must_use]
    pub const fn turned_over(self) -> bool {
        self.spin >= TURN
    }
}

/// Rows start at the left, including a short last row. The origin is the
/// middle of the full grid. Positive y points toward the thrower.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mat {
    pub cards: u16,
    pub columns: u16,
}

impl Mat {
    #[must_use]
    pub fn new(cards: u16) -> Self {
        let columns = if cards < 5 {
            cards
        } else {
            cards.div_ceil(6).max(5)
        };
        Self { cards, columns }
    }

    #[must_use]
    pub fn rows(&self) -> u16 {
        self.cards.div_ceil(self.columns.max(1))
    }

    #[must_use]
    pub fn center(&self, cell: u16) -> (i32, i32) {
        assert!(cell < self.cards);
        (
            coordinate(cell % self.columns, self.columns, DX),
            coordinate(cell / self.columns, self.rows(), DY),
        )
    }
}

fn coordinate(index: u16, count: u16, spacing: i32) -> i32 {
    i32::from(index) * spacing - i32::from(count.saturating_sub(1)) * spacing / 2
}

impl Release {
    /// Cap the magnitude before computing how far each component carries
    /// the card. The sum of the squares can reach 2^63 for untrusted input.
    fn velocity(self) -> (i32, i32, i32) {
        let vx = i64::from(self.vx);
        let vy = i64::from(self.vy);
        let raw =
            i64::try_from(((vx * vx).unsigned_abs() + (vy * vy).unsigned_abs()).isqrt()).unwrap();
        let speed = raw.min(MAX_SPEED);
        let component = |v: i64| i32::try_from(v * speed / raw.max(1)).unwrap();
        (component(vx), component(vy), i32::try_from(speed).unwrap())
    }

    /// Limit a player's release to 300 mm beyond the outside edges of the mat.
    #[must_use]
    pub fn clamped(self, mat: &Mat) -> Self {
        let limit =
            |count: u16, spacing: i32| (i32::from(count) * spacing - GAP).max(0) / 2 + 30_000;
        let x = limit(mat.columns, DX);
        let y = limit(mat.rows(), DY);
        let (vx, vy, _) = self.velocity();
        Self {
            x: self.x.clamp(-x, x),
            y: self.y.clamp(-y, y),
            vx,
            vy,
            yaw: self.yaw.clamp(-90_000, 90_000),
        }
    }
}

#[must_use]
pub fn land(release: Release) -> Rest {
    let (vx, vy, speed) = release.velocity();
    Rest {
        x: release.x.saturating_add(vx * CARRY),
        y: release.y.saturating_add(vy * CARRY),
        yaw: release.yaw,
        spin: speed * TURN / FLIP_SPEED,
    }
}

/// Bhaskara's sine approximation at tenths of a degree, scaled by 10,000.
fn sin(angle: i32) -> i64 {
    let angle = angle.rem_euclid(TURN);
    let d = i64::from(angle % (TURN / 2) / 100);
    let p = d * (1800 - d);
    let value = 40_000 * p / (4_050_000 - p);
    if angle >= TURN / 2 { -value } else { value }
}

type Point = (i64, i64);

fn axes(yaw: i32) -> [Point; 2] {
    let s = sin(yaw);
    let c = sin(yaw.rem_euclid(TURN) + 90_000);
    [(c, s), (-s, c)]
}

fn corners(x: i32, y: i32, [(c, s), _]: [Point; 2]) -> [Point; 4] {
    [(-1, -1), (1, -1), (1, 1), (-1, 1)].map(|(a, b)| {
        let dx = a * i64::from(WIDTH / 2);
        let dy = b * i64::from(HEIGHT / 2);
        (
            i64::from(x) + (dx * c - dy * s) / SCALE,
            i64::from(y) + (dx * s + dy * c) / SCALE,
        )
    })
}

fn projection(points: &[Point; 4], (u, v): Point) -> (i64, i64) {
    let values = points.map(|(x, y)| x * u + y * v);
    (*values.iter().min().unwrap(), *values.iter().max().unwrap())
}

/// A card's half diagonal plus half a cell's card width or height is
/// less than 1.5 cell spacings. Only the nearest row or column and its
/// two neighbors can overlap, even when the landing is at an angle.
fn nearby(position: i32, count: u16, spacing: i32) -> std::ops::Range<u16> {
    let offset = i64::from(position) - i64::from(coordinate(0, count, spacing));
    let nearest = (offset + i64::from(spacing / 2)).div_euclid(i64::from(spacing));
    let bound = |i: i64| u16::try_from(i.clamp(0, i64::from(count))).unwrap();
    bound(nearest - 1)..bound(nearest + 2)
}

/// Cells touched in mat order. On each axis of both cards the projections
/// must overlap by more than a point. A shared edge alone does not count.
pub fn touched(mat: &Mat, rest: &Rest) -> impl Iterator<Item = u16> {
    let rows = if rest.turned_over() {
        nearby(rest.y, mat.rows(), DY)
    } else {
        0..0
    };
    let columns = nearby(rest.x, mat.columns, DX);
    let rotated = axes(rest.yaw);
    let upright = axes(0);
    let thrown = corners(rest.x, rest.y, rotated);
    let tests = [rotated[0], rotated[1], upright[0], upright[1]]
        .map(|axis| (axis, projection(&thrown, axis)));
    crate::OneAtATime(rows.flat_map(move |row| {
        columns.clone().filter_map(move |column| {
            let cell = row.checked_mul(mat.columns)?.checked_add(column)?;
            if cell >= mat.cards {
                return None;
            }
            let (x, y) = mat.center(cell);
            let card = corners(x, y, upright);
            tests
                .iter()
                .all(|&(axis, (low, high))| {
                    let (min, max) = projection(&card, axis);
                    low < max && min < high
                })
                .then_some(cell)
        })
    }))
}

/// An offset from a chosen cell's center and the intended orientation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Aim {
    pub x: i32,
    pub y: i32,
    pub yaw: i32,
}

const fn upright(x: i32, y: i32) -> Aim {
    Aim {
        x: x * DX / 2,
        y: y * DY / 2,
        yaw: 0,
    }
}

pub const AIMS: [Aim; 10] = [
    upright(0, 0),
    upright(-1, 0),
    upright(1, 0),
    upright(0, -1),
    upright(0, 1),
    upright(-1, -1),
    upright(1, -1),
    upright(-1, 1),
    upright(1, 1),
    Aim {
        x: 0,
        y: 0,
        yaw: 90_000,
    },
];

/// Draw an agent's release from independent uniform 64-bit words. Twelve
/// independent unit uniforms sum to a variable of mean six and variance one.
#[must_use]
pub fn aimed(mat: &Mat, cell: u16, aim: Aim, mut draws: impl FnMut() -> u64) -> Release {
    let mut error = |deviation: i64| {
        let sum: i64 = (0..12).map(|_| i64::try_from(draws() >> 48).unwrap()).sum();
        i32::try_from((sum - 6 * 65_535) * deviation / 65_536).unwrap()
    };
    let (x, y) = mat.center(cell);
    let x = x + aim.x + error(3200);
    let y = y + aim.y + 750 * CARRY + error(3200);
    let speed = i64::from((750 + error(210)).max(0));
    // One radian is approximately 57,296 thousandths of a degree.
    let direction = error(120) * 57_296 / 1000;
    let [(cos, sin), _] = axes(direction);
    Release {
        x,
        y,
        vx: i32::try_from(speed * sin / SCALE).unwrap(),
        vy: i32::try_from(-speed * cos / SCALE).unwrap(),
        yaw: aim.yaw + error(12_000),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_throw_needs_a_full_turn() {
        let release = Release {
            vx: 499,
            ..Release::default()
        };
        let short = land(release);
        assert!(!short.turned_over());
        assert!(touched(&Mat::new(5), &short).next().is_none());
        let full = land(Release { vx: 500, ..release });
        assert!(full.turned_over());
        assert_eq!(full.x, 7500);
        assert_eq!(full.spin, TURN);
    }

    #[test]
    fn a_throw_is_limited_even_at_extreme_inputs() {
        let release = Release {
            x: i32::MIN,
            y: i32::MAX,
            vx: i32::MIN,
            vy: i32::MIN,
            yaw: i32::MAX,
        };
        let limited = release.clamped(&Mat::new(1));
        assert_eq!(
            (limited.x, limited.y, limited.yaw),
            (-33_150, 34_400, 90_000)
        );
        assert_eq!((limited.vx, limited.vy), (-1767, -1767));
        assert_eq!(land(release).spin, 5 * TURN);
    }

    #[test]
    fn mats_start_each_row_on_the_left() {
        assert_eq!(
            [0, 1, 4, 5, 30, 60].map(|n| Mat::new(n).columns),
            [0, 1, 4, 5, 5, 10]
        );
        let mat = Mat::new(6);
        assert_eq!(mat.center(0), (-2 * DX, -DY / 2));
        assert_eq!(mat.center(5), (-2 * DX, DY / 2));
        let rest = Rest {
            x: 0,
            y: DY / 2,
            yaw: 0,
            spin: TURN,
        };
        assert_eq!(touched(&mat, &rest).count(), 0);
        assert_eq!(touched(&Mat::new(0), &rest).count(), 0);
    }

    #[test]
    fn a_throw_overlaps_only_cards_whose_interiors_it_reaches() {
        let mat = Mat::new(5);
        let hits = |x, y, yaw| {
            touched(
                &mat,
                &Rest {
                    x,
                    y,
                    yaw,
                    spin: TURN,
                },
            )
            .collect::<Vec<_>>()
        };
        assert_eq!(hits(0, 0, 0), [2]);
        assert_eq!(hits(DX / 2, 0, 0), [2, 3]);
        assert_eq!(hits(0, 0, 90_000), [1, 2, 3]);
        assert_eq!(hits(WIDTH, 0, 0), [3]);
        assert_eq!(hits(WIDTH - 1, 0, 0), [2, 3]);
        assert!(hits(0, HEIGHT, 0).is_empty());
        assert_eq!(hits(0, HEIGHT - 1, 0), [2]);
    }

    #[test]
    fn a_steady_hand_reaches_each_aim_on_the_mat() {
        let mat = Mat::new(12);
        let (x, y) = mat.center(6);
        for aim in AIMS {
            // A pair of opposite draws has exactly the mean of the uniform distribution.
            let mut draws = [0, u64::MAX].into_iter().cycle();
            let release = aimed(&mat, 6, aim, || draws.next().unwrap());
            let rest = land(release);
            assert_eq!((rest.x, rest.y, rest.yaw), (x + aim.x, y + aim.y, aim.yaw));
        }
    }

    #[test]
    fn aimed_throws_hit_a_lone_card_about_four_times_in_five() {
        let mat = Mat::new(1);
        let mut seed = 17_u64;
        let mut draw = || {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            seed
        };
        let hits = (0..20_000)
            .filter(|_| {
                let rest = land(aimed(&mat, 0, AIMS[0], &mut draw));
                touched(&mat, &rest).next().is_some()
            })
            .count();
        assert!((15_200..=17_200).contains(&hits), "{hits} hits");
    }
}
