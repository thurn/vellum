//! Checks that no prompt control or badge hides how many cards the opponent holds.

use game_hud::hud::badges;
use game_hud::prompts::bar::NAME as PROMPT;
use kit_base::data::profiles::SizeClass;
use kit_frame::frame::{Frame, Role, StateBits};
use kit_probe::agent::seen::{flat_controls, in_or_under, opaque};
use kit_probe::agent::{Context, Fault, Rule, Subject, tree::locator_of};
use kit_scene::hit::{bounds, intersection, visible_bounds};

/// How much of a card's height a control may lie over. The phone's `prompt.browser` slot lies
/// over the feet of the cards, which leaves the backs, and so their number, in sight.
const FOOT: f32 = 0.25;

/// No prompt control or badge covers the backs of the opponent's hand, which show how many
/// cards they hold. The generic check "covers nothing" (`kit_probe::agent::covers`) lets a
/// control lie over a card that the prompt does not mark, so it passed while the phone's
/// "Lands" and "View Battlefield" buttons hid the whole hand. Only the phone's layouts are
/// judged.
#[must_use]
pub fn hand_covered(frame: &Frame, context: &Context) -> Vec<Fault> {
    if context.size_class != SizeClass::Compact {
        return Vec::new();
    }
    let cards: Vec<_> = (0..frame.resolved.len() as u32)
        .filter(|&index| {
            let element = &frame.resolved[index as usize];
            element.role == Role::Card
                && element.place.label() == "hand.theirs"
                && opaque(frame, context, index)
                && ![StateBits::MOVING, StateBits::HELD, StateBits::HOVERED]
                    .iter()
                    .any(|&bit| element.state.has(bit))
        })
        .filter_map(|index| Some((index, visible_bounds(&frame.resolved[index as usize])?)))
        .collect();
    if cards.is_empty() {
        return Vec::new();
    }
    let in_prompt = |index| {
        in_or_under(frame, index, |element| {
            element.role == Role::Region && frame.name(element.name) == PROMPT
        })
    };
    let mut faults = Vec::new();
    let controls = flat_controls(frame).filter(|&index| in_prompt(index));
    // Most badge plates pass presses through to the table, so they are absent from flat_controls.
    let plates = (0..frame.resolved.len() as u32).filter(|&index| {
        let plate = &frame.resolved[index as usize];
        matches!(plate.role, Role::Region | Role::Button)
            && frame
                .resolved
                .get(plate.parent as usize)
                .is_some_and(|parent| frame.name(parent.name) == badges::NAME)
    });
    for control in controls
        .chain(plates)
        .filter(|&index| opaque(frame, context, index))
    {
        let Some(over) = visible_bounds(&frame.resolved[control as usize]) else {
            continue;
        };
        for &(card, under) in &cards {
            if intersection(over, under).is_none_or(|shared| shared.height <= under.height * FOOT) {
                continue;
            }
            let elements = [control, card].map(|index| Subject {
                locator: locator_of(frame, index),
                rect: bounds(&frame.resolved[index as usize]),
            });
            faults.push(Fault {
                rule: Rule::Overlap,
                message: format!(
                    "{} covers {} in the opponent's hand",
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
