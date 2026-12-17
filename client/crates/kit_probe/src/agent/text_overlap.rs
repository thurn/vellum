//! The "text overlaps nothing" interface check (docs/vellum-3d.md, "Interface checks"): a line
//! of text drawn over another element's text or over a control is unreadable, and the "no
//! overlap" check sees neither, since it compares only interactive elements. A float of the
//! flat layer, such as a life total or a pool, is laid out as text too, so its lines count.

use std::collections::BTreeSet;

use super::checks::{fault, subject};
use super::fault::{Context, Fault, Rule};
use super::seen::{flat_controls, opaque, seen_lines, shrunk};
use glam::Vec2;
use kit_frame::frame::{Frame, Place, Role, StateBits};
use kit_scene::hit::{intersection, is_within, visible_bounds, within};
use kit_ui::input::Rect;

/// Text overlaps nothing: no line of text (`Frame::lines`) crosses a line of another element's
/// text or an interactive element of the flat layer, unless one of the two elements holds the
/// other in the tree, as a button holds its label. Each line is judged by the part its
/// element's clip shows, and a line whose element is no more opaque than `context.audit.transparent`
/// is not seen, nor is a line of an element that is leaving (`StateBits::DEPARTING`), which is
/// drawn only while it fades away, as a dropdown's list fades over the controls under it as it
/// closes. Cards are left out, as they are of "no overlap": the table's cards lie under
/// the flat layer by design. One fault names each pair of elements once.
#[must_use]
pub fn text_overlap(frame: &Frame, context: &Context) -> Vec<Fault> {
    let lines: Vec<(u32, Rect)> = seen_lines(frame, context)
        .into_iter()
        .filter(|&(index, _)| {
            !frame.resolved[index as usize]
                .state
                .has(StateBits::DEPARTING)
        })
        .collect();
    let controls: Vec<(u32, Rect)> = flat_controls(frame)
        .filter(|&index| opaque(frame, context, index) && !draws_nothing(frame, index))
        .filter_map(|index| {
            let rect = visible_bounds(&frame.resolved[index as usize])?;
            Some((index, shrunk(rect)?))
        })
        .collect();
    let mut pairs = BTreeSet::new();
    for (at, &(first, a)) in lines.iter().enumerate() {
        let others = (lines[at + 1..]
            .iter()
            .map(|&(index, rect)| (index, rect, true)))
        .chain(controls.iter().map(|&(index, rect)| (index, rect, false)));
        for (second, b, line) in others {
            let related = is_within(frame, first, second) || is_within(frame, second, first);
            let Some(shared) = intersection(a, b) else {
                continue;
            };
            if related || hidden(frame, (first, a, true), (second, b, line), shared) {
                continue;
            }
            pairs.insert((first.min(second), first.max(second)));
        }
    }
    pairs
        .into_iter()
        .map(|(first, second)| {
            let (a, b) = (subject(frame, first), subject(frame, second));
            fault(
                Rule::TextOverlap,
                context,
                format!("text of {} overlaps {}", a.describe(), b.describe()),
                vec![a, b],
            )
        })
        .collect()
}

/// Whether the control `index` draws nothing: it has no fill or rim of its own and holds no
/// element, such as the clear button over the opponent's revealed cards on the phone, which
/// only takes the press that lands on the faces under it. Text over it hides nothing and
/// leaves nothing unreadable, so a pool's numbers may stand there.
fn draws_nothing(frame: &Frame, index: u32) -> bool {
    !frame.resolved[index as usize].state.has(StateBits::PAINTED)
        && !(0..frame.resolved.len() as u32)
            .any(|other| other != index && is_within(frame, other, index))
}

/// Whether the lower of the two elements, each given with its box and whether that box is a
/// line of text, is hidden where their boxes meet, so that it is not seen and overlaps nothing. A third panel drawn over both that
/// covers the middle of the shared part hides it, as an open menu covers the prompt under it.
/// Where the upper element is a label, not a control, its own panel or a panel holding it hides
/// a line of text only when it covers the line whole: a label that covers part of a line leaves
/// the rest of it showing beside it, as a phone's prompt pill over the lower half of the step
/// banner's words cuts them in two. A control is drawn over what lies under it on purpose, as a
/// prompt's button stands over a fading notice, a dropdown's list (`Role::List`) hides what
/// lies under any part of it, since it opens over the headings and fields beside its field and
/// cuts a wider heading at its edge on purpose, and a control under a panel is hidden by a
/// panel over the middle of the shared part, as a tooltip over the edge of the toggle beside
/// the one it names covers that edge.
fn hidden(
    frame: &Frame,
    first: (u32, Rect, bool),
    second: (u32, Rect, bool),
    shared: Rect,
) -> bool {
    let middle = Vec2::new(
        shared.x + shared.width / 2.0,
        shared.y + shared.height / 2.0,
    );
    let ((behind, under, line), (front, _, _)) = if frame.compare_paint(first.0, second.0).is_le() {
        (first, second)
    } else {
        (second, first)
    };
    let corners = [
        Vec2::new(under.x, under.y),
        Vec2::new(under.x + under.width, under.y),
        Vec2::new(under.x, under.y + under.height),
        Vec2::new(under.x + under.width, under.y + under.height),
    ];
    frame
        .paint_order()
        .skip_while(|&other| other != behind)
        .skip(1)
        .filter(|&other| covers(frame, behind, other))
        .any(|other| {
            let element = &frame.resolved[other as usize];
            if line
                && !frame.resolved[front as usize].interactive
                && element.role != Role::List
                && is_within(frame, front, other)
            {
                corners.iter().all(|&corner| within(element, corner))
            } else {
                within(element, middle)
            }
        })
}

/// Whether element `other`, drawn after element `behind`, can cover it: a panel of the flat
/// layer outside `behind`, as `hit::painted_over` counts one.
fn covers(frame: &Frame, behind: u32, other: u32) -> bool {
    let element = &frame.resolved[other as usize];
    element.place == Place::Layer
        && element.state.has(StateBits::PAINTED)
        && !element.state.has(StateBits::DIMMING | StateBits::PASSES)
        && element.opacity > 0.0
        && !is_within(frame, other, behind)
}
