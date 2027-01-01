//! Checks that what a prompt asks can be read, and leaves the card it asks about readable.

use game_hud::prompts::bar::NAME as PROMPT;
use kit_base::geometry::Rect;
use kit_frame::frame::{Frame, Place, Resolved, Role, StateBits};
use kit_probe::agent::{Context, Fault, Rule, Subject, seen, tree::locator_of};
use kit_scene::hit::{bounds, intersection, painted_over, visible_bounds};

use super::stack::stack_items;

/// The front item of the stack, whose text says what a prompt about it asks: the last one drawn.
/// `None` while it is moving, held or raised to be read. Hovering it does not make the item
/// behind it the front one.
fn front_of_stack(frame: &Frame, context: &Context) -> Option<u32> {
    let front = stack_items(frame, context).max_by(|&a, &b| frame.compare_paint(a, b))?;
    let state = frame.resolved[front as usize].state;
    let away = [StateBits::MOVING, StateBits::HELD, StateBits::RAISED]
        .iter()
        .any(|&bit| state.has(bit));
    (!away).then_some(front)
}

/// Whether element `index` is text that says what a prompt asks: a text in the prompt's region
/// that is not a button's label.
fn is_question(frame: &Frame, index: u32) -> bool {
    frame.resolved[index as usize].role == Role::Text
        && !seen::in_or_under(frame, index, |parent| parent.interactive)
        && seen::in_or_under(frame, index, |parent| {
            parent.role == Role::Region && frame.name(parent.name) == PROMPT
        })
}

/// Whether element `index` is one of the buttons that change a recipient's share of a division,
/// which stand in a region named after the share.
fn changes_share(frame: &Frame, index: u32) -> bool {
    seen::in_or_under(frame, index, |parent| {
        let name = frame.name(parent.name);
        parent.role == Role::Region && (name.starts_with("share ") || name == "player share")
    })
}

/// Asking control: no control is drawn over a line of what a prompt asks, as the phone's phase
/// button stood over the end of a question as wide as the screen. "Text overlaps nothing"
/// allows a control over a line of text, because a button may stand over a notice that fades,
/// but a question stays until it is answered and must be readable all that time. A line under a
/// panel that holds the control, such as an open menu, is not judged. Nor are the buttons that
/// change a share of a division (`prompts::divide`): beside a small card with no clear place they
/// stand over the question's edge, because without them the prompt could not be answered.
#[must_use]
pub fn asking_control(frame: &Frame, context: &Context) -> Vec<Fault> {
    let controls: Vec<(u32, Rect)> = seen::flat_controls(frame)
        .filter(|&index| seen::opaque(frame, context, index) && !changes_share(frame, index))
        .filter_map(|index| {
            let rect = visible_bounds(&frame.resolved[index as usize])?;
            Some((index, seen::shrunk(rect)?))
        })
        .collect();
    let mut faults: Vec<(u32, u32)> = seen::seen_lines(frame, context)
        .into_iter()
        .filter(|&(index, _)| {
            is_question(frame, index)
                && !frame.resolved[index as usize]
                    .state
                    .has(StateBits::DEPARTING)
        })
        .flat_map(|(index, line)| {
            controls.iter().filter_map(move |&(control, rect)| {
                let meet = intersection(line, rect)?;
                (painted_over(frame, index, meet.centre()) == Some(control))
                    .then_some((index, control))
            })
        })
        .collect();
    faults.dedup();
    faults
        .into_iter()
        .map(|(index, control)| {
            let [under, over] = [index, control].map(|index| Subject {
                locator: locator_of(frame, index),
                rect: bounds(&frame.resolved[index as usize]),
            });
            Fault {
                rule: Rule::TextOverlap,
                message: format!(
                    "{} covers {}, which says what the prompt asks",
                    over.describe(),
                    under.describe()
                ),
                elements: vec![under, over],
                at: context.at,
            }
        })
        .collect()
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
    if shaded(frame, context, face) {
        return Vec::new();
    }
    (0..frame.resolved.len() as u32)
        .filter_map(|index| {
            let element = &frame.resolved[index as usize];
            let rect = asks(frame, context, index)
                .then(|| visible_bounds(element))
                .flatten()?;
            let meet = intersection(rect, face)?;
            painted_over(frame, index, meet.centre())
                .is_none()
                .then_some((index, rect))
        })
        .map(|(index, rect)| {
            covered(
                frame,
                context,
                (index, rect),
                card,
                "the card on the stack that is asking",
            )
        })
        .collect()
}

/// Bare words: a prompt's words that reach a permanent have something drawn behind them. The
/// glyphs of a desktop dock's question have only a thin shadow, so its first letters could not
/// be read over the planeswalker at the end of the viewer's back row. "Covers nothing" lets text
/// lie over cards, since a long question may have to, so this asks for a panel or a band
/// (`StateBits::PAINTED`) of the words' own or of an element that holds them. A shade over the
/// permanent serves as well, and a permanent that moves or is raised is not judged.
#[must_use]
pub fn bare_words(frame: &Frame, context: &Context) -> Vec<Fault> {
    let permanents = || {
        (0..frame.resolved.len() as u32).filter(|&index| {
            let element = &frame.resolved[index as usize];
            element.role == Role::Card
                && element.place.label().starts_with("battlefield.")
                && seen::opaque(frame, context, index)
                && ![
                    StateBits::MOVING,
                    StateBits::HELD,
                    StateBits::HOVERED,
                    StateBits::RAISED,
                ]
                .iter()
                .any(|&bit| element.state.has(bit))
        })
    };
    let mut faults: Vec<Fault> = Vec::new();
    for (index, line) in seen::seen_lines(frame, context) {
        let backed = || {
            seen::in_or_under(frame, index, |element| {
                element.state.has(StateBits::PAINTED)
            })
        };
        if !asks(frame, context, index) || backed() {
            continue;
        }
        let under = permanents().find(|&card| {
            visible_bounds(&frame.resolved[card as usize])
                .and_then(seen::shrunk)
                .is_some_and(|face| {
                    intersection(line, face).is_some_and(|meet| {
                        painted_over(frame, index, meet.centre()).is_none()
                            && !shaded(frame, context, face)
                    })
                })
        });
        let Some(card) = under else { continue };
        let fault = covered(
            frame,
            context,
            (index, bounds(&frame.resolved[index as usize])),
            card,
            "with nothing drawn behind its words",
        );
        // A question on several lines is one fault.
        if faults.last() != Some(&fault) {
            faults.push(fault);
        }
    }
    faults
}

/// Whether `element` is drawn on the flat layer and is not leaving.
fn drawn(element: &Resolved, context: &Context) -> bool {
    element.place == Place::Layer
        && !element.state.has(StateBits::DEPARTING)
        && element.opacity > context.audit.transparent
}

/// Whether element `index` is part of what the open prompt asks: its text outside its controls.
fn asks(frame: &Frame, context: &Context, index: u32) -> bool {
    let element = &frame.resolved[index as usize];
    drawn(element, context) && is_question(frame, index)
}

/// Whether a panel such as a prompt's shade lies over the whole of a card's `face`.
fn shaded(frame: &Frame, context: &Context, face: Rect) -> bool {
    frame.resolved.iter().any(|element| {
        drawn(element, context)
            && element.role == Role::Region
            && element.state.has(StateBits::PAINTED)
            && visible_bounds(element).is_some_and(|shade| shade.encloses(face, Rect::ROUNDING))
    })
}

/// The fault of a prompt's words, given with their box, that cover `card`, with `why` it matters.
fn covered(
    frame: &Frame,
    context: &Context,
    (index, rect): (u32, Rect),
    card: u32,
    why: &str,
) -> Fault {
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
        message: format!("{} covers {}, {why}", over.describe(), under.describe()),
        elements: vec![over, under],
        at: context.at,
    }
}
