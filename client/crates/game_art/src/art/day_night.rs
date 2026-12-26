//! The sun and the moon that stand for day and night (CR 732.1): on the game's badge, and in the
//! emblem shown mid-table when one turns into the other.
//!
//! Arena shows a small landscape by day or by night at the left edge of the table, and a round
//! picture of the sky mid-table as it changes (`woCWwYZ7hcs` 40:11.5). Vellum draws its own
//! pictures from the same rounded fills as the monarch's crown.

use kit_base::tokens::color;
use kit_ui::element::{Element, Position, Shadow, Shown, holder};
use vellum_protocol::protocol::DayNight;

/// The side of the emblem in logical points.
pub const EMBLEM: f32 = 200.0;
/// The sun or moon's share of the emblem's side.
const EMBLEM_MARK: f32 = 0.6;

const DAY_SKY: [u8; 4] = [58, 122, 184, 255];
const NIGHT_SKY: [u8; 4] = [26, 32, 84, 255];
const MOON: [u8; 4] = [226, 230, 244, 255];
const CRATER: [u8; 4] = [184, 190, 214, 255];

/// Stars in the emblem's night sky, as the middle and the side, in shares of the emblem's side.
const STARS: [[f32; 3]; 6] = [
    [0.24, 0.24, 0.025],
    [0.14, 0.46, 0.018],
    [0.47, 0.11, 0.018],
    [0.77, 0.22, 0.03],
    [0.87, 0.5, 0.02],
    [0.3, 0.86, 0.022],
];

/// A disc of `color` whose middle is at `x`, `y` and which is `side` across.
fn disc(x: f32, y: f32, side: f32, color: [u8; 4]) -> Element {
    holder()
        .position(Position::Absolute)
        .inset([Some(y - side / 2.0), None, None, Some(x - side / 2.0)])
        .width(side)
        .height(side)
        .radius(side / 2.0)
        .background(color)
        .passes(true)
}

/// The sun by day or the moon by night on a badge's plate, `height` points tall and as wide.
#[must_use]
pub fn mark(day_night: DayNight, height: f32) -> Element {
    picture(day_night, height, color::TIP)
}

/// The sun or the moon, `height` points tall and as wide, on a ground of the color `behind`.
fn picture(day_night: DayNight, height: f32, behind: [u8; 4]) -> Element {
    let unit = height / 12.0;
    let square = holder().width(height).height(height).passes(true);
    match day_night {
        DayNight::Day => {
            // Four strokes through the middle, whose ends show past the sun as eight rays. The
            // slanted ones reach in from the corners of their box, so that all are as long.
            let long = 11.4;
            let slant = long * std::f32::consts::FRAC_1_SQRT_2;
            let straight = |w: f32, h: f32| {
                holder()
                    .position(Position::Absolute)
                    .inset([
                        Some((6.0 - h / 2.0) * unit),
                        None,
                        None,
                        Some((6.0 - w / 2.0) * unit),
                    ])
                    .width(w * unit)
                    .height(h * unit)
                    .passes(true)
            };
            let ray = |rising| {
                let mut stroke = straight(slant, slant).color(color::GOLD);
                stroke.shows = Some(Shown::Diagonal {
                    rising,
                    thickness: 1.1 * unit,
                });
                stroke
            };
            let bar = |w, h| straight(w, h).radius(0.55 * unit).background(color::GOLD);
            square
                .children([bar(long + 0.6, 1.1), bar(1.1, long + 0.6)])
                .children([true, false].map(ray))
                // A gap parts the rays from the disc.
                .child(disc(6.0 * unit, 6.0 * unit, 8.0 * unit, behind))
                .child(disc(6.0 * unit, 6.0 * unit, 6.4 * unit, color::GOLD))
        }
        DayNight::Night => square
            .child(disc(6.0 * unit, 6.0 * unit, 10.4 * unit, MOON))
            .children(
                [[4.2, 4.4, 2.6], [7.9, 6.2, 1.8], [5.2, 8.3, 1.5]]
                    .map(|[x, y, side]| disc(x * unit, y * unit, side * unit, CRATER)),
            ),
    }
}

/// The emblem shown mid-table as it becomes day or night: the sun or the moon in a round sky.
#[must_use]
pub fn emblem(day_night: DayNight) -> Element {
    let (sky, glow) = match day_night {
        DayNight::Day => (DAY_SKY, color::GOLD),
        DayNight::Night => (NIGHT_SKY, MOON),
    };
    let [red, green, blue, _] = glow;
    let mut round = holder()
        .width(EMBLEM)
        .height(EMBLEM)
        .radius(EMBLEM / 2.0)
        .background(sky)
        .border((color::METAL, 2.0))
        .box_shadow(vec![Shadow::new(0.0, 0.0, 28.0, [red, green, blue, 120])]);
    if day_night == DayNight::Night {
        round = round
            .children(STARS.map(|[x, y, side]| disc(x * EMBLEM, y * EMBLEM, side * EMBLEM, MOON)));
    }
    let side = EMBLEM * EMBLEM_MARK;
    let place = (EMBLEM - side) / 2.0;
    round.child(
        picture(day_night, side, sky)
            .position(Position::Absolute)
            .inset([Some(place), None, None, Some(place)]),
    )
}
