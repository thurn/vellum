//! The picture of day and of night: a sun or a moon behind a line of trees, under a dome of sky.
//!
//! Arena shows such a picture twice. A small one stands at the left edge of the table for as long
//! as it is day or night, and a large one opens over the middle of the table when that changes,
//! with rays around the sun and stars around the moon (`woCWwYZ7hcs` 36:45 for day and 40:11.5
//! for night). Vellum draws both from the shapes here. An atlas cell is keyed by its width in
//! whole points, so the picture comes in the sizes of [`Size`].

use std::f32::consts::{PI, TAU};

use glam::Vec2;
use kit_base::atlas::IconId;
use kit_base::atlas::artwork::{CoverageLayer, CoveragePaint, CoverageRamp, LayerCell};
use kit_ui::element::{Element, Shown, holder};
use kit_ui::widgets::icons::{IconLayer, LayeredIcon, cell_width};
use vellum_protocol::protocol::DayNight;

/// How large the picture is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Size {
    /// On a plate of the phone's row of badges.
    Small,
    /// On a plate of the desktop's row of badges.
    Medium,
    /// Over the table, with its rays or stars.
    Large,
}

const SIZES: [Size; 3] = [Size::Small, Size::Medium, Size::Large];

impl Size {
    /// Logical points per artwork unit.
    const fn scale(self) -> f32 {
        match self {
            Self::Small => 0.22,
            Self::Medium => 0.36,
            Self::Large => 1.5,
        }
    }

    /// The box the picture is drawn in, in artwork units: left, top, width and height.
    const fn view(self) -> [f32; 4] {
        match self {
            Self::Small | Self::Medium => [-88.0, -88.0, 176.0, 146.0],
            Self::Large => [-120.0, -120.0, 240.0, 184.0],
        }
    }

    /// The width and height the picture takes, in logical points.
    #[must_use]
    pub const fn points(self) -> Vec2 {
        let [_, _, width, height] = self.view();
        Vec2::new(width * self.scale(), height * self.scale())
    }

    /// The larger of the two badge sizes that fits a plate `height` points tall.
    #[must_use]
    pub fn on_plate(height: f32) -> Self {
        if Self::Medium.points().y < height {
            Self::Medium
        } else {
            Self::Small
        }
    }
}

/// One part of the picture, which is one atlas cell in each size it is drawn in.
#[derive(Clone, Copy)]
enum Part {
    Sky,
    Rays,
    Stars,
    /// The sun or the moon.
    Disc,
    Trees,
}

const PARTS: [Part; 5] = [Part::Sky, Part::Rays, Part::Stars, Part::Disc, Part::Trees];

/// The dome's radius, and how far under its middle it is cut off, in artwork units.
const DOME: f32 = 84.0;
const FLOOR: f32 = 50.0;
/// The middle of the sun or the moon, and its radius.
const DISC: (Vec2, f32) = (Vec2::new(0.0, -14.0), 40.0);
/// The tree tops from left to right, each with half the width of its tree at the floor. The
/// middle ones are low, so that the disc shows between the tall ones.
const TREES: [[f32; 3]; 9] = [
    [-70.0, 26.0, 15.0],
    [-54.0, 8.0, 17.0],
    [-37.0, -4.0, 18.0],
    [-20.0, 16.0, 15.0],
    [-3.0, 24.0, 15.0],
    [14.0, 12.0, 16.0],
    [33.0, 2.0, 18.0],
    [53.0, 12.0, 17.0],
    [70.0, 28.0, 14.0],
];
/// The stars around the moon: x, y and radius.
const STARS: [[f32; 3]; 7] = [
    [-98.0, -8.0, 12.0],
    [-78.0, -66.0, 16.0],
    [-30.0, -102.0, 11.0],
    [24.0, -100.0, 16.0],
    [74.0, -70.0, 12.0],
    [102.0, -28.0, 16.0],
    [96.0, 22.0, 10.0],
];

/// The first icon id after the emblem's.
pub(super) const END_ICON: u16 = super::spinner::END_ICON + PARTS.len() as u16;

const fn icon(part: Part) -> IconId {
    IconId(super::spinner::END_ICON + part as u16)
}

/// The rectangle `part`'s cell covers, in artwork units, with room for its blur.
const fn view(part: Part) -> [f32; 4] {
    match part {
        Part::Sky => [-88.0, -88.0, 176.0, 142.0],
        Part::Rays | Part::Stars => [-120.0, -120.0, 240.0, 184.0],
        Part::Disc => [-58.0, -72.0, 116.0, 116.0],
        Part::Trees => [-88.0, -10.0, 176.0, 68.0],
    }
}

/// Whether `size` shows `part`: only the large picture has rays and stars.
const fn shows(size: Size, part: Part) -> bool {
    matches!(size, Size::Large) || !matches!(part, Part::Rays | Part::Stars)
}

fn cell(part: Part, size: Size) -> LayerCell {
    let view = view(part);
    LayerCell {
        icon: icon(part),
        view,
        size: cell_width(view[2], size.scale()),
        // The large picture is up for two seconds and has few fine edges. One texel to a point,
        // or half of one for the glowing rays and stars, leaves atlas pages for glyphs.
        max_scale: match (size, part) {
            (Size::Large, Part::Rays | Part::Stars) => Some(0.5),
            (Size::Large, _) => Some(1.0),
            _ => None,
        },
    }
}

fn cells() -> impl Iterator<Item = (Part, LayerCell)> {
    SIZES.into_iter().flat_map(|size| {
        (PARTS.into_iter())
            .filter(move |&part| shows(size, part))
            .map(move |part| (part, cell(part, size)))
    })
}

pub(super) fn atlas_cells() -> impl Iterator<Item = LayerCell> {
    cells().map(|(_, cell)| cell)
}

pub(super) fn atlas_artwork() -> impl Iterator<Item = CoverageLayer> {
    cells().map(|(part, cell)| {
        let (blur, glow_opacity) = match part {
            Part::Sky | Part::Trees => (0.0, None),
            Part::Rays | Part::Stars => (3.0, Some(0.6)),
            Part::Disc => (5.0, Some(0.7)),
        };
        CoverageLayer {
            cell,
            outlines: (outlines(part).into_iter())
                .map(|outline| (outline, true))
                .collect(),
            paint: CoveragePaint {
                fill: true,
                stroke: None,
            },
            ramp: CoverageRamp::None,
            blur,
            drop: 0.0,
            glow_opacity,
        }
    })
}

/// The closed outlines `part` is filled inside.
fn outlines(part: Part) -> Vec<Vec<Vec2>> {
    match part {
        Part::Sky => {
            // The arc from the floor's right end over the top to its left end.
            let end = (FLOOR / DOME).asin();
            let sweep = PI + 2.0 * end;
            let arc = (0_u16..=96)
                .map(|step| Vec2::from_angle(end - sweep * f32::from(step) / 96.0) * DOME)
                .collect();
            vec![arc]
        }
        Part::Rays => (0_u16..15)
            .map(|index| {
                // The rays fan over the top of the dome, long and short in turn.
                let out = Vec2::from_angle(-PI - 0.2 + (PI + 0.4) * f32::from(index) / 14.0);
                let length = if index % 2 == 0 { 26.0 } else { 16.0 };
                let across = out.perp() * 4.0;
                vec![
                    out * (DOME + 6.0) + across,
                    out * (DOME + 6.0 + length),
                    out * (DOME + 6.0) - across,
                ]
            })
            .collect(),
        Part::Stars => (STARS.into_iter())
            .map(|[x, y, radius]| {
                // Four long points with the waist between them drawn in.
                (0_u16..8)
                    .map(|point| {
                        let reach = if point % 2 == 0 {
                            radius
                        } else {
                            radius * 0.24
                        };
                        Vec2::new(x, y) + Vec2::from_angle(TAU * f32::from(point) / 8.0) * reach
                    })
                    .collect()
            })
            .collect(),
        Part::Disc => {
            let (middle, radius) = DISC;
            let circle = (0_u16..96)
                .map(|step| middle + Vec2::from_angle(TAU * f32::from(step) / 96.0) * radius)
                .collect();
            vec![circle]
        }
        Part::Trees => {
            let ground = FLOOR - 8.0;
            let mut outlines: Vec<Vec<Vec2>> = (TREES.into_iter())
                .map(|[x, top, half]| {
                    vec![
                        Vec2::new(x - half, ground + 2.0),
                        Vec2::new(x, top),
                        Vec2::new(x + half, ground + 2.0),
                    ]
                })
                .collect();
            // The ground is a little wider than the dome it closes.
            outlines.push(vec![
                Vec2::new(-82.0, ground),
                Vec2::new(82.0, ground),
                Vec2::new(86.0, FLOOR + 5.0),
                Vec2::new(-86.0, FLOOR + 5.0),
            ]);
            outlines
        }
    }
}

const fn layer(part: Part, color: [u8; 4]) -> IconLayer {
    IconLayer {
        icon: icon(part),
        view: view(part),
        color,
        // Only the large picture is drawn highlighted, with its rays or stars.
        highlight: matches!(part, Part::Rays | Part::Stars),
        rotation: 0.0,
    }
}

const DAY: [IconLayer; 4] = [
    layer(Part::Rays, [255, 226, 120, 255]),
    layer(Part::Sky, [240, 186, 62, 255]),
    layer(Part::Disc, [255, 250, 218, 255]),
    layer(Part::Trees, [122, 74, 18, 255]),
];

const NIGHT: [IconLayer; 4] = [
    layer(Part::Sky, [50, 86, 190, 255]),
    layer(Part::Stars, [220, 234, 255, 255]),
    layer(Part::Disc, [236, 240, 255, 255]),
    layer(Part::Trees, [34, 26, 92, 255]),
];

/// The picture of `time` at `size`, in a box of [`Size::points`].
#[must_use]
pub fn picture(time: DayNight, size: Size) -> Element {
    let points = size.points();
    let [left, top, _, _] = size.view();
    let mut element = holder().width(points.x).height(points.y).passes(true);
    element.shows = Some(Shown::Layers(LayeredIcon {
        layers: match time {
            DayNight::Day => &DAY,
            DayNight::Night => &NIGHT,
        },
        origin: [left, top],
        scale: size.scale(),
        highlighted: matches!(size, Size::Large),
        highlight_baseline_only: false,
    }));
    element
}
