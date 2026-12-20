//! The pointer-route part of the "reachable" interface check (docs/vellum-3d.md, "Interface
//! checks"). The frame checks find what a press reaches by the frame's paint order, but the live
//! client routes the pointer through the screen layer's own pick (`Layer::pointer_target`). When
//! the two disagree, a control is drawn on top and still never takes the pointer, as the last
//! item of a dropdown's list did when the row under it took its hover and its press.

use glam::Vec2;

use super::checks::{fault, subject};
use super::fault::{Context, Fault, Rule};
use super::press::pressable;
use kit_frame::frame::{ElementId, Frame, Place, Role};
use kit_scene::hit::{Overlaps, bounds, hit, hit_with_overlaps, is_within, visible_bounds};

/// Reachable, by the pointer's route: for every interactive flat-layer element that a hit test of
/// `frame` at the centre of its visible part reaches, `route` at that centre (the element the
/// live pointer would hover and press there, or `None` when it reaches no screen-layer element)
/// gives that element or one inside it. `route` is asked once, for every such centre in turn,
/// and answers each in the same order. Cards are judged by the frame's own hit test alone, since
/// the client routes them through the table.
#[must_use]
pub fn pointer_route(
    frame: &Frame,
    context: &Context,
    route: impl FnOnce(&[Vec2]) -> Vec<Option<ElementId>>,
) -> Vec<Fault> {
    pointer_route_with_overlaps(frame, context, None, route)
}

/// [`pointer_route`], reusing a spatial overlap index already built for `frame` without lifting
/// swaps.
#[must_use]
pub fn pointer_route_with_overlaps(
    frame: &Frame,
    context: &Context,
    overlaps: Option<&Overlaps>,
    route: impl FnOnce(&[Vec2]) -> Vec<Option<ElementId>>,
) -> Vec<Fault> {
    let mut faults = Vec::new();
    let mut judged = Vec::new();
    let mut centres = Vec::new();
    for index in pressable(frame) {
        let element = &frame.resolved[index as usize];
        if element.role == Role::Card || element.place != Place::Layer {
            continue;
        }
        let rect = visible_bounds(element).unwrap_or_else(|| bounds(element));
        let center = rect.centre();
        // A control the frame itself leaves out of reach is the frame check's fault already.
        let reached = match overlaps {
            Some(overlaps) => hit_with_overlaps(frame, overlaps, center),
            None => hit(frame, center),
        };
        if !reached.is_some_and(|at| is_within(frame, at, index)) {
            continue;
        }
        judged.push(index);
        centres.push(center);
    }
    if judged.is_empty() {
        return faults;
    }
    let routes = route(&centres);
    for (index, routed) in judged.into_iter().zip(routes) {
        let records = |id: ElementId| {
            (0..frame.resolved.len() as u32).filter(move |&other| {
                let record = &frame.resolved[other as usize];
                record.id == id && record.place == Place::Layer
            })
        };
        if routed.is_some_and(|id| records(id).any(|other| is_within(frame, other, index))) {
            continue;
        }
        let mut subjects = vec![subject(frame, index)];
        let reached = routed.and_then(|id| records(id).next());
        if let Some(other) = reached {
            subjects.push(subject(frame, other));
        }
        let message = match reached {
            Some(_) => format!(
                "a press at the centre of {} reaches {} on the pointer's route, though the frame \
                 draws {} on top",
                subjects[0].describe(),
                subjects[1].describe(),
                subjects[0].describe(),
            ),
            None => format!(
                "a press at the centre of {} reaches no control on the pointer's route, though \
                 the frame draws it on top",
                subjects[0].describe()
            ),
        };
        faults.push(fault(Rule::Reachable, context, message, subjects));
    }
    faults
}
