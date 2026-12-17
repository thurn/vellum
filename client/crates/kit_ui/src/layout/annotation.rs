//! An inline help button follows the actual end of the last shaped line.
//! The caption reserves its width before shaping, even when translated.
//! The button's target starts where the words end, so no part of it lies over
//! them and a press on the last letter still reaches the row.

use super::{Node, text_top};
use crate::element::{Position, Shown};
use crate::widgets::icons;
use kit_frame::frame::Role;

impl Node {
    pub(super) fn position_annotation(&mut self) {
        if !matches!(self.element.role, Role::Toggle | Role::Custom("preference")) {
            return;
        }
        let [label, control, info] = self.children.as_mut_slice() else {
            return;
        };
        if !matches!(info.element.shows, Some(Shown::Icon(icons::INFO, _)))
            || info.element.style.position != Position::Absolute
        {
            return;
        }
        let Some(block) = label.block.as_ref() else {
            return;
        };
        let Some(line) = block.lines.last() else {
            return;
        };
        let mut x = label.content.x + line.rect.x + line.rect.width;
        // Leave the middle of a toggle available to a pointer aimed at the row. The button
        // moves right past it, never left, where it would stand over the words.
        if self.element.role == Role::Toggle {
            let middle = self.rect.x + self.rect.width / 2.0;
            if x <= middle && middle < x + info.rect.width {
                x = (middle + 1.0).min(control.rect.x - info.rect.width);
            }
        }
        let baseline = label.content.y + text_top(label, block.height) + line.rect.y;
        let y = (baseline + (line.rect.height - info.rect.height) / 2.0)
            .min(self.rect.y + self.rect.height - info.rect.height)
            .max(self.rect.y);
        info.content.x += x - info.rect.x;
        info.content.y += y - info.rect.y;
        info.rect.x = x;
        info.rect.y = y;
    }
}
