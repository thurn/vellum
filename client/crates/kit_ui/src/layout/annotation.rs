//! An inline help button follows the actual end of the last shaped line.
//! The caption reserves its width before shaping, even when translated.
//! The button's target starts where the words end, so no part of it lies over
//! them and a press on the last letter still reaches the row. Its drawn glyph
//! sits near the left edge of that target, separated from the text by a
//! word-space gap and vertically centered on the line's cap height.

use super::{Node, text_top};
use crate::element::{Position, Shown};
use crate::widgets::icons;
use kit_base::geometry::Rect;
use kit_frame::frame::Role;

/// Transparent margin outside the circle stroke of `icons::INFO`, as a fraction
/// of the sprite side: the circle has radius 9 and stroke 1.8 in a 24-unit box.
const INFO_MARGIN_FRACTION: f32 = (12.0 - (9.0 + 1.8 / 2.0)) / 24.0;

/// Desired gap from the end of the last shaped line to the circle stroke of
/// `icons::INFO`, as a fraction of the caption's font size.
const WORD_SPACE_RATIO: f32 = 0.16;

fn cap_height(style: kit_text::text::TypeStyle) -> Option<f32> {
    let face = usize::from(style.font.face(style.weight, style.italic));
    let data = kit_text::text::fonts::ALL.get(face)?.data;
    kit_text::text::cap_height(data).map(|cap| cap * style.size)
}

impl Node {
    pub(super) fn position_annotation(&mut self) {
        if !matches!(self.element.role, Role::Toggle | Role::Custom("preference")) {
            return;
        }
        let [label, control, info] = self.children.as_mut_slice() else {
            return;
        };
        let Some(Shown::Icon(icons::INFO, side)) = info.element.shows else {
            return;
        };
        if info.element.style.position != Position::Absolute {
            return;
        }
        let Some(block) = label.block.as_ref() else {
            return;
        };
        let Some(line) = block.lines.last() else {
            return;
        };
        let mut x = label.content.x + line.rect.right();
        // Leave the middle of a toggle available to a pointer aimed at the row. The button
        // moves right past it, never left, where it would stand over the words.
        if self.element.role == Role::Toggle {
            let middle = self.rect.x + self.rect.width / 2.0;
            if x <= middle && middle < x + info.rect.width {
                x = (middle + 1.0).min(control.rect.x - info.rect.width);
            }
        }
        let style = block.base.style;
        let points = f32::from(side);
        let icon_margin = INFO_MARGIN_FRACTION * points;
        let icon_x = x + (style.size * WORD_SPACE_RATIO - icon_margin).max(0.0);
        let line_top = label.content.y + text_top(label, block.height);
        let center_y = cap_height(style)
            .map_or(line_top + line.rect.y + line.rect.height / 2.0, |cap| {
                line_top + line.baseline - cap / 2.0
            });
        // A target taller than the last line of a wrapped caption would reach up over the words
        // of the line above, so it starts at the last line's top instead.
        let highest = if block.lines.len() > 1 {
            line_top + line.rect.y
        } else {
            self.rect.y
        };
        let y = (center_y - info.rect.height / 2.0)
            .min(self.rect.bottom() - info.rect.height)
            .max(highest);
        info.rect.x = x;
        info.rect.y = y;
        info.content = Rect {
            x: icon_x,
            y: center_y - points / 2.0,
            width: points,
            height: points,
        };
    }
}
