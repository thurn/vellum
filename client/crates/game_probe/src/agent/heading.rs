//! Checks that a prompt's title is written larger than the line under it.

use game_hud::prompts::SHARE_AMOUNT;
use game_hud::prompts::bar::NAME as PROMPT;
use kit_frame::frame::{Frame, Role, StateBits};
use kit_probe::agent::seen::{in_or_under, opaque};
use kit_probe::agent::{Context, Fault, Rule, Subject, tree::locator_of};
use kit_scene::hit::bounds;

/// A text of a prompt and the largest type size among its lines.
#[derive(Clone, Copy)]
struct Words {
    element: u32,
    parent: u32,
    size: f32,
}

/// The title and subtitle of the open prompt: the first two texts that share a parent in the
/// prompt and are not part of a control, where the second is right under the first. Each target's
/// share of divided damage is no subtitle, though its card can stand right under the title, and
/// nor is text further down or above. `None` for a prompt with only a title.
fn heading(frame: &Frame) -> Option<(Words, Words)> {
    let mut title: Option<Words> = None;
    let mut lines = frame.lines.iter().peekable();
    while let Some(line) = lines.next() {
        let mut size = line.size;
        while let Some(next) = lines.next_if(|next| next.element == line.element) {
            size = size.max(next.size);
        }
        let element = &frame.resolved[line.element as usize];
        let asks = element.role == Role::Text
            && !element.state.has(StateBits::DEPARTING)
            && !frame.name(element.name).starts_with(SHARE_AMOUNT)
            && !in_or_under(frame, line.element, |parent| parent.interactive)
            && in_or_under(frame, line.element, |parent| {
                parent.role == Role::Region && frame.name(parent.name) == PROMPT
            });
        if !asks {
            continue;
        }
        let words = Words {
            element: line.element,
            parent: element.parent,
            size,
        };
        match title {
            None => title = Some(words),
            Some(title) => {
                let above = bounds(&frame.resolved[title.element as usize]);
                let gap = bounds(element).y - above.bottom();
                return (title.parent == words.parent && gap.abs() < title.size)
                    .then_some((title, words));
            }
        }
    }
    None
}

/// Heading sizes: a prompt's subtitle is set in smaller type than its title. The two use
/// different typefaces, and at one size the subtitle's looks the larger, so equal sizes are a
/// fault too. A title that shrank to the least size the profile allows is not judged, because
/// the subtitle cannot be smaller than that.
#[must_use]
pub fn heading_sizes(frame: &Frame, context: &Context) -> Option<Fault> {
    let (title, subtitle) = heading(frame)?;
    let least = context.checks.text_points.unwrap_or(0.0);
    if subtitle.size < title.size
        || subtitle.size <= least
        || !opaque(frame, context, title.element)
        || !opaque(frame, context, subtitle.element)
    {
        return None;
    }
    let subject = |words: Words| Subject {
        locator: locator_of(frame, words.element),
        rect: bounds(&frame.resolved[words.element as usize]),
    };
    let (above, below) = (subject(title), subject(subtitle));
    Some(Fault {
        rule: Rule::HeadingSizes,
        message: format!(
            "{} is {} points, not smaller than its title, {}, at {}",
            below.describe(),
            subtitle.size,
            above.describe(),
            title.size
        ),
        elements: vec![above, below],
        at: context.at,
    })
}

/// How many headings with a subtitle `heading_sizes` judges in `frame`.
pub(super) fn count(frame: &Frame) -> usize {
    usize::from(heading(frame).is_some())
}
