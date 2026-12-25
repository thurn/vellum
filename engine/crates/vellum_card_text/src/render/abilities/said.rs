//! Where a paragraph says what X is, and whether a triggered ability happens only once.

use crate::ability::Behavior;
use crate::effect::{Effect, Objects};

/// `text` with ", where X is `x`" after the first clause that says X: before the ", then"
/// that follows it, else at the end of its sentence.
pub(super) fn saying_x(text: &str, x: &str) -> String {
    let said = text
        .match_indices('X')
        .map(|(at, _)| at)
        .find(|&at| !text[at + 1..].starts_with(|c: char| c.is_alphabetic()));
    let Some(end) = said.and_then(|at| {
        let rest = &text[at..];
        let end = [rest.find('.'), rest.find(", then ")];
        end.into_iter().flatten().min().map(|end| at + end)
    }) else {
        return text.to_owned();
    };
    // "Creatures you control get +X/+X and gain trample, where X is ... until end of turn": two
    // changes that both say X name it before they say how long they last.
    let said = &text[..end];
    if let Some(changes) = said.strip_suffix(" until end of turn")
        && (changes.contains(" and gains ") || changes.contains(" and gain "))
    {
        return format!(
            "{changes}, where X is {x} until end of turn{}",
            &text[end..]
        );
    }
    format!("{said}, where X is {x}{}", &text[end..])
}

/// Whether the first thing a triggered ability does takes its source off the battlefield or
/// turns it over, so that the ability doesn't trigger again.
pub(super) fn removes_its_source(body: Behavior) -> bool {
    let Behavior::Data(mut effect) = body else {
        return false;
    };
    while let Effect::Sequence([first, ..]) = effect {
        effect = first;
    }
    matches!(
        effect,
        Effect::Sacrifice(Objects::This)
            | Effect::ReturnToHand(Objects::This)
            | Effect::Transform(Objects::This)
            | Effect::PutIntoLibrary {
                objects: Objects::This,
                ..
            }
            | Effect::Destroy {
                objects: Objects::AttachedTo,
                ..
            }
    )
}
