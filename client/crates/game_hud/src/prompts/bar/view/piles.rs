//! Where a prompt's instruction stands about two piles held up one over the other.

use kit_base::geometry::Rect;

use super::pill::{text_scales, words_height};
use super::{PromptSlots, beside};
use crate::hud::placement_scene::{Group, rect};

/// Where the boxes of two piles held up one over the other leave room for the pill.
#[derive(Clone, Copy)]
pub(super) struct SplitGap {
    /// The space between the two boxes, narrowed around the spell on the stack.
    between: Rect,
    /// The foot of the lower box.
    foot: f32,
}

/// The room about two piles' boxes that stand one over the other.
pub(super) fn split_gap(input: &crate::hud::HudIn, bar: Rect, gap: f32) -> Option<SplitGap> {
    let piles = crate::prompts::Piles::of(input.prompt?)?;
    let boxes =
        game_table::table::tray_boxes(&piles.held(None), input.profile.tray(), input.window.size);
    let [first, second] = boxes.as_slice() else {
        return None;
    };
    // Each pile to choose has its button under it, or beside it.
    let foot = |area: &Rect| {
        if crate::prompts::chooses_pile(input.prompt?) {
            let controls = input
                .profile
                .tray()
                .choose_controls(*area, input.window.size);
            Some(controls.bottom())
        } else {
            Some(area.bottom())
        }
    };
    let top = foot(first)?;
    if second.y <= top {
        return None;
    }
    let (mut left, mut right) = (bar.x, bar.right());
    for card in input
        .placement_scene
        .into_iter()
        .flat_map(|scene| scene.group(Group::Stack))
    {
        if card.y < second.y && card.bottom() > top {
            let before = card.x - gap;
            let after = card.right() + gap;
            if before - left >= right - after {
                right = right.min(before);
            } else {
                left = left.max(after);
            }
        }
    }
    let foot = foot(second)?;
    (right > left).then(|| SplitGap {
        between: rect(left, top, right - left, second.y - top),
        foot,
    })
}

/// How the pill stands in the gap between two piles.
#[derive(Clone, Copy)]
pub(super) struct Between {
    pub(super) gap: Rect,
    pub(super) height: f32,
    /// Whether the words stay on one line, shrunk to the gap's width (`Style::fit`).
    pub(super) one_line: bool,
    /// The font scale the words take where the player's own leaves them too tall.
    pub(super) squeezed: Option<f32>,
}

/// Where the instruction fits between two piles' boxes (`fit_between`): beside the spell on the
/// stack, or over it where the room beside it is too narrow.
pub(super) fn between_piles(
    slots: &PromptSlots<'_>,
    asks: &str,
    subtitle: Option<(&str, f32, f32)>,
    lines: (f32, f32),
) -> Option<Between> {
    let gap = slots.split_gap?.between;
    fit_between(slots, gap, asks, subtitle, lines).or_else(|| {
        let full = rect(slots.bar.x, gap.y, slots.bar.width, gap.height);
        (full.width > gap.width)
            .then(|| fit_between(slots, full, asks, subtitle, lines))
            .flatten()
    })
}

/// Fit the instruction between vertical piles, clear of their cards and labels. The words must
/// fit in the space between the two piles' boxes, but the pill's padding, which holds no words,
/// may run over the empty edges of the boxes. Where enlarged text is too tall for the gap, the
/// words take the largest smaller scale that fits (`pill_smaller_text`), as they do on the table
/// (`on_table`). On a landscape phone the boxes of a shared library's top and bottom stand too
/// close for two lines, and anywhere else the pill would cover the label of the lower pile or
/// the viewer's life total, so there the words stay on one line, shrunk where they need to be,
/// but never below the least text size the phone allows.
fn fit_between(
    slots: &PromptSlots,
    gap: Rect,
    asks: &str,
    subtitle: Option<(&str, f32, f32)>,
    (line, padding): (f32, f32),
) -> Option<Between> {
    let wrapped = text_scales(slots, subtitle.is_some()).find_map(|scale| {
        let text_height = wrapped_height(slots, gap, asks, subtitle, (line, padding), scale)?;
        Some(Between {
            gap,
            height: text_height + padding,
            one_line: false,
            squeezed: (scale < slots.font_scale).then_some(scale),
        })
    });
    if wrapped.is_some() || subtitle.is_some() {
        return wrapped;
    }
    if gap.width - 2.0 * padding < slots.word_width(asks) {
        return None;
    }
    // A profile that sets no least text size lets the words shrink not at all.
    let least = if slots.text_points > 0.0 {
        (slots.text_points / slots.metrics.pill_text).min(1.0)
    } else {
        1.0
    };
    let shrunk = (slots.pill_width(asks) - 2.0 * padding) * least + 2.0 * padding;
    (line - padding <= gap.height && shrunk <= gap.width).then_some(Between {
        gap,
        height: line,
        one_line: true,
        squeezed: None,
    })
}

/// How tall the words are at the font scale `scale`, wrapped to the width of `gap`, or none
/// where a word is wider than the gap or the lines are taller. The boxes' own edges stand clear
/// of their cards and labels, so the words may take the whole height between them.
fn wrapped_height(
    slots: &PromptSlots,
    gap: Rect,
    asks: &str,
    subtitle: Option<(&str, f32, f32)>,
    (line, padding): (f32, f32),
    scale: f32,
) -> Option<f32> {
    let inner = gap.width - 2.0 * padding;
    if inner < slots.word_width(asks) * scale / slots.font_scale {
        return None;
    }
    let lines = |words: &str, size: f32| {
        let wide = slots.metrics.text_width(words, size * scale);
        (wide / inner).ceil().max(1.0)
    };
    let mut height = (line - padding) * scale * lines(asks, slots.metrics.pill_text);
    if let Some((words, size, below_line)) = subtitle {
        let longest = words
            .split_whitespace()
            .map(|word| slots.metrics.text_width(word, size * scale))
            .fold(0.0, f32::max);
        if inner < longest {
            return None;
        }
        height += below_line * scale * lines(words, size);
    }
    (height <= gap.height).then_some(height)
}

/// Where the pill stands when `words` do not fit between two piles' boxes, as on a landscape
/// phone, whose boxes stand closer than a title and the line under it are tall: under the lower
/// box, left of the dock's buttons, with the font scale of its words there. The words take the
/// largest scale that keeps them in the viewer's strip, over the hand. At the smallest scale
/// they may reach a little way over the hand, which the prompt shades. `None` where the longest
/// word, which `min_width` holds, does not fit beside the buttons.
pub(super) fn under_piles(
    slots: &PromptSlots<'_>,
    controls: &beside::Controls,
    words: (&str, Option<(&str, f32)>),
    min_width: f32,
) -> Option<(Rect, f32)> {
    let top = slots.split_gap?.foot + slots.metrics.asked_gap;
    let left = slots.asked.x;
    let right = controls.dock_left - slots.metrics.gap;
    // Leave the gap under the piles when placing the pill across it would cross the viewer's
    // life orb; over_slot will then place the pill above the orb at full width instead of
    // wrapping its subtitle into a narrow column.
    if let Some((_, orb)) = slots
        .scene
        .and_then(crate::hud::placement_scene::PlacementScene::viewer_orb)
        && top < orb.bottom()
        && left < orb.right()
        && orb.x < right
    {
        return None;
    }
    let width = right - left;
    let placed = |scale: f32| {
        let least = min_width * scale / slots.font_scale;
        let height = words_height(words, width, scale, slots);
        (width >= least).then_some((rect(left, top, width, height), scale))
    };
    let scales = || text_scales(slots, words.1.is_some());
    scales()
        .filter_map(placed)
        .find(|(bounds, _)| bounds.bottom() <= slots.asked.bottom())
        .or_else(|| scales().filter_map(placed).last())
}
