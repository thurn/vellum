//! The boxes of a pick's tray that says whose each card is, as the cards of two players' antes:
//! one box round each player's cards, with the words for them in the strip over the cards, built
//! like a split's pile boxes.

use game_table::table::tray_boxes;
use glam::Vec2;
use kit_base::tokens::{color, size};
use kit_ui::element::{Align, Anchor, Element, TextAlign, row, text};
use vellum_protocol::prompt::PromptView;

use super::browser;
use crate::hud::HudIn;
use crate::prompts::{Piles, split};

pub(super) fn boxes(prompt: &PromptView, input: &HudIn<'_>) -> Vec<Element> {
    if prompt.tray_groups.is_empty() {
        return Vec::new();
    }
    let Some(held) = Piles::of(prompt) else {
        return Vec::new();
    };
    let space = input.profile.tray();
    let size = input.window.size;
    let (tray, scale) = space.on_window(size);
    let heading = space.heading * scale;
    let style = split::label(input);
    // A wrapped owner name can run into the cards. Extend the heading into the spare
    // space above the boxes, stopping at the live toggle below the opponent badges.
    let top = browser::place(prompt, input).map_or(tray.y, |button| tray.y.max(button.bottom()));
    let extra = (2.0 * style.size * style.line_height * input.font_scale - heading).max(0.0);
    let areas = tray_boxes(&held.held(None), space, size);
    (prompt.tray_groups.iter().zip(areas))
        .map(|(group, mut area)| {
            let rise = extra.min((area.y - top).max(0.0));
            area.y -= rise;
            area.height += rise;
            let words = input.words.format(&group.label);
            let mut group_box = row()
                .name(&words)
                .width(area.width)
                .height(area.height)
                .align_items(Align::Start)
                .passes(true)
                .border((color::TRAY_PILE_RIM, size::TRAY_PILE_BORDER))
                .radius(size::TRAY_PILE_RADIUS)
                .child(
                    text(&words)
                        .style(style)
                        .color(color::HEADING)
                        .text_align(TextAlign::Center)
                        .grow(1.0)
                        .min_height(heading + rise),
                );
            group_box.anchor = Some(Anchor::Point(Vec2::new(area.x, area.y), Vec2::ZERO));
            group_box
        })
        .collect()
}
