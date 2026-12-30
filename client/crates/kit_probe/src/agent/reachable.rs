//! The "reachable" interface check (docs/vellum-3d.md, "Interface checks") and the shared
//! spatial reuse bundle passed from multi-frame audits.

use super::checks::{SIZE_TOLERANCE, fault, subject};
use super::fault::{Context, Fault, Rule};
use super::press::pressable;
use kit_frame::frame::{Frame, Place, Role, StateBits};
use kit_scene::hit::{
    Overlaps, Scratch, bounds, covering, has_free_rect_in, has_press_square, hit,
    hit_with_overlaps, is_within, painted_over, press_area, visible_bounds,
};
use kit_ui::input::{Rect, Size};

/// The most covering elements a "reachable" fault names.
const MOST_COVERING: usize = 6;

/// Reusable spatial data and cache state passed into frame checks from a multi-frame audit.
pub struct ReachableReuse<'a> {
    pub skip_reachable: bool,
    pub overlaps: Option<&'a Overlaps>,
    pub free_rects: &'a [(u32, Rect)],
    pub scratch: &'a mut Scratch,
}

/// Reachable: a hit test at the centre of the visible part of an interactive flat-layer element
/// (its box cut to its clip) returns that element (or something inside it), and no later
/// element of the flat layer is drawn on a panel over that centre, which a press would go
/// through but which would cover the element's look (`hit::painted_over`). Every interactive card
/// at rest has an uncovered area at least the profile's target size square where a hit test
/// returns it, or is uncovered and at least that large with the press margin around it
/// (`hit::press_area`), as a card drawn 36 points wide on a touch layout is pressed over 40. A
/// card with something over part of it is measured with the margin beside the rest of it
/// (`hit::has_press_square`). A compact table card marked `SMALL_TARGET` must have a reachable
/// area of at least one logical point on each side.
/// Cards are judged only on a frame where nothing on the table moves: a card passing over another
/// covers it for a moment, which leaves no card out of reach, and so does a card that an animation
/// holds still between two moves (`StateBits::PAUSED`). A control that only a moving or held
/// card covers is likewise left unjudged for that frame. A hand card the pointer has up out
/// of the fan is judged where it rests in the fan (`Frame::lifted`), as the pointer's hit test
/// finds it: a press on a card the raised card covers moves the pointer there first, which lowers
/// the raised card and raises the one beneath.
#[must_use]
pub fn reachable(frame: &Frame, context: &Context) -> Vec<Fault> {
    reachable_with(frame, context, None, &[], &mut Scratch::default())
}

/// [`reachable`], reusing `shared_overlaps` (built for `frame` with `lifted` swapped),
/// `free_rects` (largest upright free rectangles already computed for that resting frame, sorted
/// by element index), and `scratch` buffers when the caller already has them.
#[must_use]
pub fn reachable_with(
    frame: &Frame,
    context: &Context,
    shared_overlaps: Option<&Overlaps>,
    free_rects: &[(u32, Rect)],
    scratch: &mut Scratch,
) -> Vec<Fault> {
    let resting;
    let frame = if frame.lifted.is_empty() {
        frame
    } else {
        let mut copy = frame.clone();
        copy.swap_lifted();
        resting = copy;
        &resting
    };
    let side = context.checks.target_points;
    let mut faults = Vec::new();
    // Built on the first card at rest when no shared index was supplied.
    let mut owned_overlaps: Option<Overlaps> = None;
    let still = !frame.resolved.iter().any(|element| {
        [StateBits::MOVING, StateBits::HELD, StateBits::PAUSED]
            .iter()
            .any(|&bit| element.state.has(bit))
    });
    for index in pressable(frame) {
        let element = &frame.resolved[index as usize];
        if element.role == Role::Card {
            if still {
                let overlaps = shared_overlaps
                    .unwrap_or_else(|| owned_overlaps.get_or_insert_with(|| Overlaps::new(frame)));
                let minimum = if element.state.has(StateBits::SMALL_TARGET) {
                    1.0
                } else {
                    side
                };
                if let Some(found) = reachable_card(
                    frame, context, index, minimum, overlaps, free_rects, scratch,
                ) {
                    faults.push(found);
                }
            }
            continue;
        }
        if element.place != Place::Layer {
            continue;
        }
        // A row scrolled half out of its list is pressed on the part the list still shows.
        let rect = visible_bounds(element).unwrap_or_else(|| bounds(element));
        let center = rect.centre();
        let reached = match shared_overlaps.or(owned_overlaps.as_ref()) {
            Some(overlaps) => hit_with_overlaps(frame, overlaps, center),
            None => hit(frame, center),
        };
        if reached.is_some_and(|at| is_within(frame, at, index)) {
            if let Some(over) = painted_over(frame, index, center) {
                let subjects = vec![subject(frame, index), subject(frame, over)];
                let message = format!(
                    "{} is drawn under {}, which a press goes through",
                    subjects[0].describe(),
                    subjects[1].describe()
                );
                faults.push(fault(Rule::Reachable, context, message, subjects));
            }
            continue;
        }
        // A card in flight or in the pointer's hand passes over the controls for a moment, as it
        // passes over other cards, and leaves no control out of reach.
        if reached.is_some_and(|at| {
            let over = &frame.resolved[at as usize];
            over.role == Role::Card
                && (over.state.has(StateBits::MOVING) || over.state.has(StateBits::HELD))
        }) {
            continue;
        }
        let mut subjects = vec![subject(frame, index)];
        let message = match reached {
            Some(other) => {
                subjects.push(subject(frame, other));
                format!(
                    "a press at the centre of {} reaches {}",
                    subjects[0].describe(),
                    subjects[1].describe()
                )
            }
            None => format!(
                "a press at the centre of {} reaches nothing",
                subjects[0].describe()
            ),
        };
        faults.push(fault(Rule::Reachable, context, message, subjects));
    }
    faults
}

fn reachable_card(
    frame: &Frame,
    context: &Context,
    index: u32,
    side: f32,
    overlaps: &Overlaps,
    free_rects: &[(u32, Rect)],
    scratch: &mut Scratch,
) -> Option<Fault> {
    let (width, height) = (side, side);
    // A strip laid out at exactly the target measures a hair under it in `f32`
    // (see `SIZE_TOLERANCE`), so the square searched for is that much smaller.
    let min = Size {
        width: width - SIZE_TOLERANCE,
        height: height - SIZE_TOLERANCE,
    };
    let known_free = free_rects
        .binary_search_by_key(&index, |&(i, _)| i)
        .is_ok_and(|pos| {
            let rect = free_rects[pos].1;
            rect.width >= min.width && rect.height >= min.height
        });
    // An uncovered card is pressed over its box and the margin around it.
    let with_margin = known_free
        || press_area(frame, overlaps, index)
            .is_some_and(|area| area.width >= width && area.height >= height);
    if with_margin
        || has_free_rect_in(frame, overlaps, index, min, scratch)
        || has_press_square(frame, overlaps, index, min.width)
    {
        return None;
    }
    let subject = subject(frame, index);
    let over: Vec<String> = covering(frame, overlaps, index)
        .into_iter()
        .take(MOST_COVERING)
        .map(|other| super::checks::subject(frame, other).describe())
        .collect();
    Some(fault(
        Rule::Reachable,
        context,
        format!(
            "{} has no uncovered area {width} by {height} points where a press reaches it; under \
             {}",
            subject.describe(),
            if over.is_empty() {
                "nothing".to_owned()
            } else {
                over.join(", ")
            }
        ),
        vec![subject],
    ))
}
