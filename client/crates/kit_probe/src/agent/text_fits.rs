//! The "text fits" interface check (docs/vellum-3d.md, "Interface checks"): a line of text
//! cut off by its box, by the window's edge or by what the system draws over the window's edges
//! cannot be read. The "whole labels" check beside it finds the words that a button's label lost
//! to an ellipsis.

use super::checks::{fault, subject};
use super::fault::{Context, Fault, Rule};
use super::seen::{in_or_under, opaque};
use kit_frame::frame::{Frame, Place, Role};
use kit_scene::hit::{bounds, intersection};
use kit_ui::input::Rect;

/// Text fits: no laid-out line of text reaches outside its element's box, as a line wider than
/// the box, or lines that together are taller than it, would. Nor does the part of a line its
/// clip shows reach past the window's edge: a box sized to its text fits the text however wide it
/// is, so a line too wide for a phone otherwise passes while the window cuts off its ends. A
/// line of the flat layer that is not on a card must also stay inside the window's safe area,
/// since what the system draws over its edges hides the line as the edge would: a prompt's title
/// drawn at the top of a laptop's window in full screen sits under the camera notch. A card's
/// text is left to the card, which a hand holds partly past the edge on purpose ("on screen"),
/// and so is text no more opaque than `context.audit.transparent`, which is not seen. Half a
/// point of slack allows for rounding where a line meets the edge exactly.
#[must_use]
pub fn text_fits(frame: &Frame, context: &Context) -> Vec<Fault> {
    let window = Rect {
        x: -0.5,
        y: -0.5,
        width: context.size.width + 1.0,
        height: context.size.height + 1.0,
    };
    let inset = context.safe_area;
    let safe = Rect {
        x: window.x + inset.left,
        y: window.y + inset.top,
        width: window.width - inset.left - inset.right,
        height: window.height - inset.top - inset.bottom,
    };
    frame
        .lines
        .iter()
        .filter_map(|line| {
            let element = &frame.resolved[line.element as usize];
            let shown = element
                .clip
                .map_or(Some(line.rect), |clip| intersection(line.rect, clip));
            let kept_safe = element.place == Place::Layer
                && opaque(frame, context, line.element)
                && !in_or_under(frame, line.element, |element| element.role == Role::Card);
            let place = if !bounds(element).encloses(line.rect, Rect::ROUNDING) {
                "its box"
            } else if shown.is_some_and(|shown| !window.encloses(shown, Rect::ROUNDING)) {
                "the window"
            } else if kept_safe && shown.is_some_and(|shown| !safe.encloses(shown, Rect::ROUNDING))
            {
                "the safe area"
            } else {
                return None;
            };
            let subject = subject(frame, line.element);
            Some(fault(
                Rule::TextFits,
                context,
                format!(
                    "a line of {}'s text ({}) reaches outside {place}",
                    subject.describe(),
                    super::fault::rect_text(line.rect)
                ),
                vec![subject],
            ))
        })
        .collect()
}

/// Whole labels: no button seen on the flat layer shows a label that was cut to fit it, since
/// "Opp…" does not say what pressing the button does. Other text may end with an ellipsis, as a
/// long player name does. The interface tests leave this check out in the pseudo-locales, whose
/// words are longer than the buttons allow for.
#[must_use]
pub fn whole_labels(frame: &Frame, context: &Context) -> Vec<Fault> {
    let mut last = None;
    (frame.lines.iter())
        .filter(|line| {
            let element = &frame.resolved[line.element as usize];
            line.cut
                && element.role == Role::Button
                && element.place == Place::Layer
                && opaque(frame, context, line.element)
        })
        // The lines of one label follow each other.
        .filter(move |line| last.replace(line.element) != Some(line.element))
        .map(|line| {
            let subject = subject(frame, line.element);
            fault(
                Rule::WholeLabels,
                context,
                format!("the label of {} is cut short", subject.describe()),
                vec![subject],
            )
        })
        .collect()
}
