//! Checks that a prompt leaves the card it asks about readable.

use game_hud::prompts::bar::NAME as PROMPT;
use kit_base::geometry::Rect;
use kit_frame::frame::{Frame, Place, Resolved, Role, StateBits};
use kit_probe::agent::{Context, Fault, Rule, Subject, seen, tree::locator_of};
use kit_scene::hit::{bounds, intersection, painted_over, visible_bounds};

use super::stack::stack_cards;

/// The front item of the stack, whose text says what a prompt about it asks: the last one drawn.
/// `None` while it is raised to be read.
fn front_of_stack(frame: &Frame, context: &Context) -> Option<u32> {
    let front = stack_cards(frame, context).max_by(|&a, &b| frame.compare_paint(a, b))?;
    let raised = frame.resolved[front as usize].state.has(StateBits::RAISED);
    (!raised).then_some(front)
}

/// Asking card: the words of what a prompt asks, and the pill they may be written on, do not cover
/// the front item of the stack, as `stack_covered` holds of the prompt's buttons. "Covers nothing"
/// lets the flat layer lie over a card on purpose, but a prompt about a spell or ability cannot be
/// answered while its question hides the text. A region behind the words is not judged, because
/// the desktop heading's band fades out to nothing long before its ends. While the prompt holds
/// cards up to choose from, it shades the whole table, the stack included, so nothing is judged.
/// A pair under a third panel, such as an open menu, is not judged either.
#[must_use]
pub fn asking_card(frame: &Frame, context: &Context) -> Vec<Fault> {
    let Some(card) = front_of_stack(frame, context) else {
        return Vec::new();
    };
    let Some(face) = visible_bounds(&frame.resolved[card as usize]).and_then(seen::shrunk) else {
        return Vec::new();
    };
    let drawn = |element: &Resolved| {
        element.place == Place::Layer
            && !element.state.has(StateBits::DEPARTING)
            && element.opacity > context.audit.transparent
    };
    let shaded = frame.resolved.iter().any(|element| {
        drawn(element)
            && element.role == Role::Region
            && element.state.has(StateBits::PAINTED)
            && visible_bounds(element).is_some_and(|shade| shade.encloses(face, Rect::ROUNDING))
    });
    if shaded {
        return Vec::new();
    }
    (0..frame.resolved.len() as u32)
        .filter_map(|index| {
            let element = &frame.resolved[index as usize];
            let asks = drawn(element)
                && element.role == Role::Text
                && !seen::in_or_under(frame, index, |parent| parent.interactive)
                && seen::in_or_under(frame, index, |parent| {
                    parent.role == Role::Region && frame.name(parent.name) == PROMPT
                });
            let rect = asks.then(|| visible_bounds(element)).flatten()?;
            let meet = intersection(rect, face)?;
            painted_over(frame, index, meet.centre())
                .is_none()
                .then_some((index, rect))
        })
        .map(|(index, rect)| {
            let over = Subject {
                locator: locator_of(frame, index),
                rect,
            };
            let under = Subject {
                locator: locator_of(frame, card),
                rect: bounds(&frame.resolved[card as usize]),
            };
            Fault {
                rule: Rule::TextOverlap,
                message: format!(
                    "{} covers {}, the card on the stack that is asking",
                    over.describe(),
                    under.describe()
                ),
                elements: vec![over, under],
                at: context.at,
            }
        })
        .collect()
}
