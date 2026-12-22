//! Flat geometry in logical points, shared by painting and scene placement.

use glam::{Affine3A, Vec2};
use kit_base::geometry::plane::{ScreenPlane, Zoom};
use kit_frame::frame::{Draw, ScreenClip, StateBits};

use super::{Layer, Node, panel::mask_of};
use crate::element::{Gradient, Overflow};
use crate::input::Rect;

/// The part of the window that both `a` and `b` cover, if any.
pub(super) fn intersection(a: Rect, b: Rect) -> Option<Rect> {
    let (left, top) = (a.x.max(b.x), a.y.max(b.y));
    let right = a.right().min(b.right());
    let bottom = a.bottom().min(b.bottom());
    (right > left && bottom > top).then_some(Rect {
        x: left,
        y: top,
        width: right - left,
        height: bottom - top,
    })
}

/// A rectangle in logical points as physical pixels, at `scale` pixels to the point.
pub(super) fn scaled(rect: Rect, scale: f32) -> Rect {
    Rect {
        x: rect.x * scale,
        y: rect.y * scale,
        width: rect.width * scale,
        height: rect.height * scale,
    }
}

/// `rect` moved by `offset`.
pub(super) fn moved(rect: Rect, offset: Vec2) -> Rect {
    Rect {
        x: rect.x + offset.x,
        y: rect.y + offset.y,
        ..rect
    }
}

#[derive(Clone, Copy)]
pub(super) struct Geometry {
    pub point: Vec2,
    pub sink: Vec2,
    pub rect: Rect,
    pub painted: Rect,
    pub zoom: Zoom,
    pub scaled: bool,
}

impl Layer {
    /// Finds the first screen element named `name` in tree order.
    #[must_use]
    pub fn screen_element(&self, name: &str) -> Option<kit_frame::frame::ElementId> {
        fn find(node: &Node, name: &str) -> Option<kit_frame::frame::ElementId> {
            if node.element.name == name {
                return Some(node.id);
            }
            node.children.iter().find_map(|child| find(child, name))
        }
        self.screen.as_ref().and_then(|node| find(node, name))
    }

    /// Returns the laid-out border box of `element` in the current screen, in logical points.
    #[must_use]
    pub fn element_rect(&self, element: kit_frame::frame::ElementId) -> Option<Rect> {
        self.find(element).map(|node| node.rect)
    }

    /// Sets the pose of a decorative element and its children without changing their layout.
    pub fn pose_element(
        &mut self,
        element: Option<kit_frame::frame::ElementId>,
        offset: Vec2,
        scale: Vec2,
    ) {
        self.element_pose = element.map(|id| (id, offset, scale));
    }

    pub(super) fn geometry(
        &self,
        node: &Node,
        point: Vec2,
        zoom: Zoom,
        state: StateBits,
    ) -> Geometry {
        let pose = self.element_pose.filter(|(id, _, _)| *id == node.id);
        let point = point + node.translation() + pose.map_or(Vec2::ZERO, |(_, offset, _)| offset);
        let sink = self.node_sink(node, state);
        let rect = moved(node.paint_rect(), point + node.offset() + sink);
        let scale = node.scale().max(0.0) * pose.map_or(Vec2::ONE, |(_, _, scale)| scale);
        let scaled = scale != Vec2::ONE;
        let zoom = if scaled {
            let pivot = Vec2::new(rect.x, rect.y)
                + Vec2::new(rect.width, rect.height) * node.element.style.scale_origin;
            zoom.inside(pivot, scale)
        } else {
            zoom
        };
        Geometry {
            point,
            sink,
            rect,
            painted: zoom.rect(rect),
            zoom,
            scaled,
        }
    }
}

impl Geometry {
    /// A node's own mask clips its panel, contents, and children.
    pub(super) fn mask(
        self,
        mask: Option<Gradient>,
        inherited: Option<ScreenClip>,
    ) -> Option<ScreenClip> {
        mask.and_then(|mask| ScreenClip::masked(self.painted, inherited, mask))
    }

    /// Overflow clips only the children. When the box already has a mask, the clip includes
    /// the same rectangle.
    pub(super) fn inside_clip(
        self,
        node: &Node,
        masked: Option<ScreenClip>,
        inherited: Option<ScreenClip>,
    ) -> Option<ScreenClip> {
        masked.or_else(|| {
            if node.element.style.overflow == Overflow::Visible {
                inherited
            } else {
                let mut clip = self.painted;
                if node.card_popup() {
                    // Rows scroll behind the popup's rim. Leave the opaque
                    // base in place between the row clip and that rim.
                    let inset = node.element.style.padding[0];
                    clip.y += inset;
                    clip.height = (clip.height - 2.0 * inset).max(0.0);
                }
                Some(ScreenClip::cut(clip, inherited))
            }
        })
    }

    pub(super) fn inside(self, node: &Node) -> Vec2 {
        if node.element.style.overflow == Overflow::Visible {
            self.point
        } else {
            self.point - node.scroll
        }
    }
}

impl Node {
    pub(super) fn mask(&self) -> Option<Gradient> {
        mask_of(self)
    }
}

/// A box's corners as a resolved element holds them: bottom left, bottom right, top right and
/// top left, on screen.
pub(super) fn corners(rect: Rect, turn: f32) -> [Vec2; 4] {
    let (right, bottom) = (rect.right(), rect.bottom());
    let corners = [
        Vec2::new(rect.x, bottom),
        Vec2::new(right, bottom),
        Vec2::new(right, rect.y),
        Vec2::new(rect.x, rect.y),
    ];
    if turn == 0.0 {
        return corners;
    }
    // A card that takes presses through its host uses the same outline as its settled face.
    let center = corners[0].midpoint(corners[2]);
    let rotation = Vec2::from_angle(turn);
    corners.map(|corner| center + rotation.rotate(corner - center))
}

/// A rounded panel runs along the diagonal. Scale a unit square to the
/// stroke’s length and thickness before rotating it so the caps stay circular.
pub(super) fn diagonal(
    camera: &ScreenPlane,
    rect: Rect,
    rising: bool,
    thickness: f32,
    tint: [u8; 4],
) -> Draw {
    let span = Vec2::new(rect.width, rect.height);
    let center = Vec2::new(rect.x, rect.y) + span / 2.0;
    let unit = Rect {
        x: center.x - 0.5,
        y: center.y - 0.5,
        width: 1.0,
        height: 1.0,
    };
    let angle = rect.height.atan2(rect.width);
    let size = Vec2::new(span.length() + thickness, thickness);
    let transform = camera.layer_transform(unit)
        * Affine3A::from_rotation_z(if rising { angle } else { -angle })
        * Affine3A::from_scale(size.extend(1.0));
    Draw::panel(transform, tint, tint, size, thickness / 2.0, 0.0)
}
