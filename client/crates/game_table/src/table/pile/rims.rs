//! The exposed edges of a pile's cards beneath the two that are drawn as cards.

use glam::{Affine3A, Mat3, Vec2, Vec3};
use kit_base::data::profiles::PileGeometry;
use kit_base::pose::Pose;
use kit_frame::frame::{Band, Draw, FrameBuilder};
use kit_space::arrange::Pile;
use vellum_protocol::protocol::Side;

use super::super::{Camera, Layout, Orientation};
use super::{PileShown, bottom_pose, edges::edges};

/// The dark fill color of a card beneath a pile's top two.
const RIM_FILL: [u8; 4] = [0x21, 0x1b, 0x18, 255];

/// The deepest card beneath a pile's top card that the web interface draws.
const DEEPEST: usize = 63;

/// Which way `side`'s piles face: as their region does, and upright for the shared piles.
pub(super) fn facing(layout: &Layout, side: Option<Side>) -> Orientation {
    side.map_or(Orientation::Upright, |side| layout.region(side).orientation)
}

/// Where the card `depth` below the top shows on the reference stage (y down). After a run of
/// full rim steps, the deeper cards close up. Upright piles spread right and turned ones spread
/// down and left (`pileThickness` and `spread` in `ui/src/game/pileLook.ts`).
pub(super) fn rim_offset(pile: &PileGeometry, facing: Orientation, depth: f32) -> Vec2 {
    let spread = f32::from(pile.rim_spread_cards);
    let thickness = pile.rim_step * depth.min(spread)
        + pile.rim_curve_span * depth / (depth + pile.rim_curve_depth);
    match facing {
        Orientation::Upright => Vec2::new(thickness, 0.0),
        Orientation::Turned => pile.opponent_rim_direction * thickness,
    }
}

/// The centre under `point`, on a plane parallel to `top` and `below` millimetres behind it.
/// Using horizontal planes for the projected offsets can put a tilted rim at the same depth
/// as the top face. The depth test then draws triangles of the rim across the face.
pub(super) fn layer_centre(camera: &Camera, top: Pose, point: Vec2, below: f32) -> Vec3 {
    let normal = top.rotation * Vec3::Z;
    let ray = camera.on_plane(point, top.position.z) - camera.eye;
    let distance = (top.position - camera.eye).dot(normal) - below;
    camera.eye + ray * (distance / ray.dot(normal))
}

/// Writes the side of `pile` beneath its top two cards as the web interface draws it: the edge
/// of each card beneath, its dark rim with a light line on the side toward the table's middle
/// (`.pile-card-rim` in `ui/src/screens/styles/card-layer.css`), spread out where the web's
/// `onPile` (`ui/src/game/pileLook.ts`) lays it. The viewer's pile shows its cards' right edges
/// to the right of the top card. The opponent's shows their near edges below it, and their
/// left edges, in a shaded line, to its left.
///
/// Each rim lies behind the two visible cards, under the point of the screen the web draws it at.
/// A rim's line shows only as far as the card above it leaves it uncovered, so a few records
/// draw what the web draws with one element a card:
///
/// - two dark records of the card mesh, under the shallowest and the deepest rim, whose union
///   is every rim's dark fill;
/// - a light stripe for each card at full rim spacing, as wide as its line
///   or the step to the card above it, whichever is narrower;
/// - one band for the rest, whose steps are narrower than a line, so that their lines meet: a
///   parallelogram swept by the edge from the first of them to the deepest.
///
/// The phone layout draws nothing beneath a pile's top card, as the web's `ui/src/stage/phone.ts`
/// draws none.
pub(super) fn write_side(
    builder: &mut FrameBuilder,
    (layout, camera): (&Layout, &Camera),
    pile: &PileShown,
    side: Orientation,
) {
    // The web draws cards down to the 63rd beneath the top (`HIDDEN_DEPTH` in
    // `ui/src/game/layout.ts`), each but the first as a rim.
    let deepest = pile.count.saturating_sub(1).min(DEEPEST);
    if deepest < 2 {
        return;
    }
    let window = camera.window.size;
    let card = camera.data.card;
    let geometry = &layout.pile;
    let rim_scale = layout.fitted_piles.map_or_else(
        || Vec2::new(window.width, window.height) / geometry.rim_stage,
        |fit| fit.rim_scale,
    );
    let bottom = bottom_pose(card, pile.base, pile.scale, pile.tilt, pile.skew);
    let top = Pile::vertical(card).pose(bottom, pile.count - 1);
    // The rims lean back with the pile's cards (`PileShown::tilt`).
    let lean = top.rotation;
    let on_screen = camera.to_screen(top.position);
    #[expect(clippy::cast_precision_loss, reason = "depth is at most 63")]
    let centre = |depth: usize, below: f32| {
        let offset = rim_offset(geometry, side, depth as f32);
        layer_centre(camera, top, on_screen + offset * rim_scale, below)
    };
    #[expect(clippy::cast_precision_loss, reason = "depth is at most 63")]
    let separation = |depth: usize| card.layer * depth as f32;

    // The web shears each pile card about its own top left corner (`skewX`), which leans its
    // sides toward the vanishing point. The same shear about a card's middle, along the card's
    // own right and up, leans that card's rim.
    let (right_way, up_way) = (lean * Vec3::X, lean * Vec3::Y);
    let shear = |pivot: Vec3| {
        if pile.skew == 0.0 {
            return Affine3A::IDENTITY;
        }
        let linear = Mat3::IDENTITY
            + Mat3::from_cols(
                right_way * -pile.skew * up_way.x,
                right_way * -pile.skew * up_way.y,
                right_way * -pile.skew * up_way.z,
            );
        Affine3A {
            matrix3: linear.into(),
            translation: (pivot - linear * pivot).into(),
        }
    };
    let low = separation(deepest) + card.layer / 2.0;
    for depth in [2, deepest] {
        let middle = centre(depth, low);
        let transform = shear(middle)
            * Affine3A::from_scale_rotation_translation(
                Vec3::new(pile.scale, pile.scale, 1.0),
                lean,
                middle,
            );
        builder.draw(Band::Opaque, Draw::table(transform, RIM_FILL));
    }
    for edge in edges(card, geometry, side, pile.scale) {
        // The band's screen span can start at the second card, but its mesh must start
        // behind that card just like the individual stripes.
        let edge_centre = |depth: usize| centre(depth, separation(depth.max(2)) + edge.below);
        let normal = lean * edge.normal;
        let on_edge = |depth: usize| edge_centre(depth) + normal * edge.half_across;
        // The card mesh squeezed to a line lying flat, its middle at `middle`, spanning `across`
        // and the card's length along the edge. The squeezed mesh keeps the card's rounded
        // corners at the line's ends, as the web's border curves into the card's corners. The
        // same mesh as the dark records, rather than a quad, keeps one pile's records in one
        // batch of draw calls.
        let line = |pivot: Vec3, middle: Vec3, across: Vec3| {
            let along = lean * edge.along * 2.0 * edge.half_along;
            let (x, y) = if edge.along == Vec3::Y {
                (across, along)
            } else {
                (along, across)
            };
            let transform = Affine3A::from_cols(
                (x / camera.data.card.width).into(),
                (y / camera.data.card.height).into(),
                (lean * Vec3::Z).into(),
                middle.into(),
            );
            Draw::table(shear(pivot) * transform, edge.tint)
        };
        let mut band_from = 1;
        if edge.stripes {
            band_from = deepest.min(usize::from(geometry.rim_spread_cards)).max(1);
            for depth in 2..=band_from {
                let width = (on_edge(depth) - on_edge(depth - 1))
                    .dot(normal)
                    .clamp(0.0, edge.line);
                if width > 0.0 {
                    let middle = on_edge(depth) - normal * width / 2.0;
                    builder.draw(
                        Band::Opaque,
                        line(edge_centre(depth), middle, normal * width),
                    );
                }
            }
        }
        if deepest > band_from {
            // The parallelogram whose sides are the edges of the band's first and last cards.
            let (near, far) = (on_edge(band_from), on_edge(deepest));
            builder.draw(
                Band::Opaque,
                line(edge_centre(band_from), (near + far) / 2.0, far - near),
            );
        }
    }
}
