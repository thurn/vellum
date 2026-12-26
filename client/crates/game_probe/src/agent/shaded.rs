//! Checks that the shade a prompt lays over the screen leaves the prompt's own buttons bright.

use game_hud::prompts::bar::NAME as PROMPT;
use kit_frame::frame::{Frame, Role, StateBits};
use kit_probe::agent::seen::in_or_under;
use kit_probe::agent::{Context, Fault, Rule, Subject, tree::locator_of};
use kit_scene::hit::bounds;

/// The place in paint order of the last dimming tint drawn (`StateBits::DIMMING`), if any.
fn tint(frame: &Frame) -> Option<u32> {
    // Most frames have none, and no element's place in paint order matters then.
    frame
        .resolved
        .iter()
        .any(|element| element.state.has(StateBits::DIMMING))
        .then(|| {
            frame.paint_order().rev().find(|&index| {
                let element = &frame.resolved[index as usize];
                element.state.has(StateBits::DIMMING)
                    && !element.state.has(StateBits::DEPARTING)
                    && element.opacity > 0.0
            })
        })
        .flatten()
}

/// The enabled buttons of the open prompt.
fn answers(frame: &Frame) -> impl Iterator<Item = u32> + '_ {
    (0..frame.resolved.len() as u32).filter(move |&index| {
        let element = &frame.resolved[index as usize];
        element.role == Role::Button
            && element.interactive
            && !element.state.has(StateBits::DISABLED)
            && !element.state.has(StateBits::DEPARTING)
            && in_or_under(frame, index, |parent| {
                parent.role == Role::Region && frame.name(parent.name) == PROMPT
            })
    })
}

/// Each button of the open prompt that a dimming tint is drawn over. The tint lets presses
/// through, so the button works, but it looks like one that is disabled.
pub fn shaded_answers<'a>(
    frame: &'a Frame,
    context: &'a Context,
) -> impl Iterator<Item = Fault> + 'a {
    tint(frame).into_iter().flat_map(move |tint| {
        let shade = bounds(&frame.resolved[tint as usize]);
        answers(frame)
            .filter(move |&index| {
                let button = bounds(&frame.resolved[index as usize]);
                let apart = button.right() <= shade.x
                    || shade.right() <= button.x
                    || button.bottom() <= shade.y
                    || shade.bottom() <= button.y;
                !apart
                    && frame
                        .paint_order()
                        .take_while(|&other| other != tint)
                        .any(|other| other == index)
            })
            .map(move |index| {
                let button = Subject {
                    locator: locator_of(frame, index),
                    rect: bounds(&frame.resolved[index as usize]),
                };
                Fault {
                    rule: Rule::Shaded,
                    message: format!("{} lies under the prompt's shade", button.describe()),
                    elements: vec![button],
                    at: context.at,
                }
            })
    })
}

/// How many buttons `shaded_answers` judges in `frame`.
pub(super) fn count(frame: &Frame) -> usize {
    tint(frame).map_or(0, |_| answers(frame).count())
}
