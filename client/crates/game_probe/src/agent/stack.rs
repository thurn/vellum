//! Checks that no control of a prompt is drawn over a spell or an ability on the stack.

use game_hud::prompts::bar::NAME as PROMPT;
use game_table::table::labels::ABILITY_ROLE;
use kit_frame::frame::{Frame, Role, StateBits};
use kit_probe::agent::seen::{flat_controls, in_or_under, opaque, shrunk};
use kit_probe::agent::{Context, Fault, Rule, Subject, tree::locator_of};
use kit_scene::hit::{bounds, intersection, is_within, painted_over, visible_bounds};

/// The spells and abilities on the stack that a player sees, whatever the pointer or an
/// animation is doing to them.
pub(super) fn stack_items<'a>(
    frame: &'a Frame,
    context: &'a Context,
) -> impl Iterator<Item = u32> + 'a {
    (0..frame.resolved.len() as u32).filter(|&index| {
        let element = &frame.resolved[index as usize];
        matches!(element.role, Role::Card | ABILITY_ROLE)
            && element.place.label() == "stack"
            && opaque(frame, context, index)
    })
}

/// The spells and abilities on the stack that a player sees at rest.
pub(super) fn stack_cards<'a>(
    frame: &'a Frame,
    context: &'a Context,
) -> impl Iterator<Item = u32> + 'a {
    stack_items(frame, context).filter(|&index| {
        let state = frame.resolved[index as usize].state;
        ![StateBits::MOVING, StateBits::HELD, StateBits::HOVERED]
            .iter()
            .any(|&bit| state.has(bit))
    })
}

/// No control of the open prompt covers a spell or an ability on the stack, which is what the
/// prompt asks about or what a player responds to. The generic check "covers nothing"
/// (`kit_probe::agent::covers`) judges only the cards the prompt marks. When a choice offered an
/// ability as a word button, nothing marked the ability, so that check passed while the prompt
/// hid most of it. A pair is not judged where another panel, such as a sheet over both or a prompt's
/// shade over the card, already hides the part where the two meet. The Undo button, which
/// stands in the window's corner and not in the prompt, may touch the edge of a deep stack.
#[must_use]
pub fn stack_covered(frame: &Frame, context: &Context) -> Vec<Fault> {
    let cards: Vec<_> = stack_cards(frame, context)
        .filter_map(|index| {
            let seen = shrunk(visible_bounds(&frame.resolved[index as usize])?)?;
            Some((index, seen))
        })
        .collect();
    if cards.is_empty() {
        return Vec::new();
    }
    let mut faults = Vec::new();
    let in_prompt = |index| {
        in_or_under(frame, index, |element| {
            element.role == Role::Region && frame.name(element.name) == PROMPT
        })
    };
    let controls =
        flat_controls(frame).filter(|&index| opaque(frame, context, index) && in_prompt(index));
    for control in controls {
        let Some(over) = visible_bounds(&frame.resolved[control as usize]).and_then(shrunk) else {
            continue;
        };
        for &(card, under) in &cards {
            let Some(shared) = intersection(over, under) else {
                continue;
            };
            let middle = shared.centre();
            let hidden = painted_over(frame, control, middle).is_some()
                || painted_over(frame, card, middle)
                    .is_some_and(|panel| !is_within(frame, panel, control));
            if hidden {
                continue;
            }
            let elements = [control, card].map(|index| Subject {
                locator: locator_of(frame, index),
                rect: bounds(&frame.resolved[index as usize]),
            });
            faults.push(Fault {
                rule: Rule::Overlap,
                message: format!(
                    "{} covers {} on the stack",
                    elements[0].describe(),
                    elements[1].describe()
                ),
                elements: elements.into(),
                at: context.at,
            });
        }
    }
    faults
}
