//! What the interface checks (docs/vellum-3d.md, "Interface checks") compare: the controls of
//! the flat layer, the parts of lines of text a clip shows, and boxes less the slack that lets
//! two of them touch. "No overlap", "text overlaps nothing", "covers nothing", "arrows cross no
//! control" and "minimum sizes" all judge the same elements, so they take them from here.

use super::fault::Context;
use super::press::pressable;
use kit_frame::frame::{Frame, Place, Resolved, Role};
use kit_scene::hit::intersection;
use kit_ui::input::Rect;

/// How far two boxes may reach into each other and not count as overlapping, in logical
/// points: a line's box is as tall as its line, leading and all, so the boxes of two lines set
/// close together may touch where no glyph does.
const SLACK: f32 = 1.0;

/// Whether `element` is a control of the flat layer: an interactive element of the flat layer
/// that is not a card. Cards are left out because rows and hands overlap them on purpose, and
/// the table's cards lie under the flat layer by design.
#[must_use]
pub fn is_flat_control(element: &Resolved) -> bool {
    element.interactive && element.place == Place::Layer && element.role != Role::Card
}

/// The indexes of the controls of the flat layer (`is_flat_control`), in drawing order.
pub fn flat_controls(frame: &Frame) -> impl Iterator<Item = u32> + '_ {
    pressable(frame).filter(|&index| is_flat_control(&frame.resolved[index as usize]))
}

/// Whether element `index` is more opaque than `context.audit.transparent`, so a player sees it.
#[must_use]
pub fn opaque(frame: &Frame, context: &Context, index: u32) -> bool {
    frame.resolved[index as usize].opacity > context.audit.transparent
}

/// Each line of text (`Frame::lines`) whose element is `opaque`, with the part its element's
/// clip shows, `shrunk`. A line its clip hides, or too thin to outlast the slack, is left out.
#[must_use]
pub fn seen_lines(frame: &Frame, context: &Context) -> Vec<(u32, Rect)> {
    frame
        .lines
        .iter()
        .filter(|line| opaque(frame, context, line.element))
        .filter_map(|line| {
            let rect = match frame.resolved[line.element as usize].clip {
                Some(clip) => intersection(line.rect, clip)?,
                None => line.rect,
            };
            Some((line.element, shrunk(rect)?))
        })
        .collect()
}

/// `rect` less `SLACK` on each side, or `None` when nothing is left.
#[must_use]
pub fn shrunk(rect: Rect) -> Option<Rect> {
    let (width, height) = (rect.width - 2.0 * SLACK, rect.height - 2.0 * SLACK);
    (width > 0.0 && height > 0.0).then_some(Rect {
        x: rect.x + SLACK,
        y: rect.y + SLACK,
        width,
        height,
    })
}

/// Whether element `index` or one of its ancestors in the tree is an element `test` accepts,
/// as a button's glyph lies inside an interactive element and a card's name inside a card.
#[must_use]
pub fn in_or_under(frame: &Frame, index: u32, test: impl Fn(&Resolved) -> bool) -> bool {
    let mut at = index;
    while at != u32::MAX {
        let element = &frame.resolved[at as usize];
        if test(element) {
            return true;
        }
        at = element.parent;
    }
    false
}
