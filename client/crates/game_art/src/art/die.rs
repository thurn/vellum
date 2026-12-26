//! A twenty-sided die seen face on, in drawing coordinates: its shadow, the hexagon its outer
//! faces fill, the front face that carries the result, and the edges between them, which are
//! the widget icon `icons::D20`. Its layers turn together through `IconLayer::rotation`.

use glam::Vec2;
use kit_base::atlas::IconId;
use kit_base::atlas::artwork::{CoverageLayer, CoveragePaint, CoverageRamp, LayerCell};
use kit_base::tokens::{color, size};
use kit_ui::element::Shadow;
use kit_ui::widgets::icons::{self, IconLayer, LayeredIcon};

/// The side of the die's box in logical points, which is also its side in artwork units.
pub const SIZE: f32 = size::DIE;
/// Artwork units in one unit of the 24-unit view box that `icons::D20` is drawn in.
const UNITS: f32 = SIZE / 24.0;
/// How far a die turns as it is thrown, in degrees: whole turns, so that it lands upright.
const SPIN: f32 = 720.0;
/// How far the shadow spreads, in artwork units.
const SHADE: f32 = 8.0;

/// The outline of the die, in view box units from its centre.
const BODY: &[Vec2] = &[
    Vec2::new(0.0, -10.0),
    Vec2::new(8.66, -5.0),
    Vec2::new(8.66, 5.0),
    Vec2::new(0.0, 10.0),
    Vec2::new(-8.66, 5.0),
    Vec2::new(-8.66, -5.0),
];
/// The front face, in view box units from the die's centre.
const FACE: &[Vec2] = &[
    Vec2::new(0.0, -7.0),
    Vec2::new(6.06, 3.5),
    Vec2::new(-6.06, 3.5),
];

/// One filled part of the die.
struct Part {
    outline: &'static [Vec2],
    tint: [u8; 4],
    /// Whether only the part's blur is drawn.
    shade: bool,
}

const PARTS: [Part; 3] = [
    Part {
        outline: BODY,
        tint: color::DIE_SHADE,
        shade: true,
    },
    Part {
        outline: BODY,
        tint: color::DIE_BODY,
        shade: false,
    },
    Part {
        outline: FACE,
        tint: color::DIE_FACE,
        shade: false,
    },
];

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a handful of parts, each about a hundred points wide"
)]
const fn cell(index: usize) -> LayerCell {
    let side = SIZE + 4.0 * SHADE;
    LayerCell {
        icon: IconId(super::day_night::END_ICON + index as u16),
        view: [-side / 2.0, -side / 2.0, side, side],
        size: side as u16,
        max_scale: None,
    }
}

pub(super) fn atlas_cells() -> impl Iterator<Item = LayerCell> {
    (0..PARTS.len()).map(cell)
}

pub(super) fn atlas_artwork() -> impl Iterator<Item = CoverageLayer> {
    PARTS.iter().zip(atlas_cells()).map(|(part, cell)| {
        let blur = if part.shade { SHADE } else { 0.0 };
        CoverageLayer {
            cell,
            outlines: vec![(part.outline.iter().map(|at| *at * UNITS).collect(), true)],
            paint: CoveragePaint {
                fill: true,
                stroke: None,
            },
            ramp: CoverageRamp::None,
            blur: Shadow::new(0.0, 0.0, blur, [0; 4]).drop_sigma(),
            drop: if part.shade { SHADE / 2.0 } else { 0.0 },
            glow_opacity: (!part.shade).then_some(0.0),
        }
    })
}

const fn layers() -> [IconLayer; PARTS.len() + 1] {
    let edges = IconLayer {
        icon: icons::D20,
        view: [-SIZE / 2.0, -SIZE / 2.0, SIZE, SIZE],
        color: color::DIE_EDGE,
        highlight: false,
        rotation: SPIN,
    };
    let mut layers = [edges; PARTS.len() + 1];
    let mut index = 0;
    while index < PARTS.len() {
        layers[index] = IconLayer {
            icon: cell(index).icon,
            view: cell(index).view,
            color: PARTS[index].tint,
            highlight: false,
            // The light stays where it is as the die turns, so its shadow does too.
            rotation: if PARTS[index].shade { 0.0 } else { SPIN },
        };
        index += 1;
    }
    layers
}

/// The die's layers. Over `icon_progress` 0 to 1 the die turns as it is thrown.
pub const fn artwork() -> LayeredIcon {
    const LAYERS: [IconLayer; PARTS.len() + 1] = layers();
    LayeredIcon {
        layers: &LAYERS,
        origin: [-SIZE / 2.0; 2],
        scale: 1.0,
        highlighted: false,
        highlight_baseline_only: false,
    }
}
