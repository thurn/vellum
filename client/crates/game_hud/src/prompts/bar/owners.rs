//! The boxes of a pick's tray that says whose each card is, as the cards of two players' antes:
//! one box round each player's cards, with the words for them in the strip over the cards, built
//! like a split's pile boxes.

use game_table::table::tray_boxes;
use glam::Vec2;
use kit_base::tokens::{color, size};
use kit_ui::element::{Align, Anchor, Element, TextAlign, row, text};
use vellum_protocol::prompt::PromptView;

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
    let heading = space.heading / (space.stage_height / size.height);
    let style = split::label(input);
    let areas = tray_boxes(&held.held(None), space, size);
    (prompt.tray_groups.iter().zip(areas))
        .map(|(group, area)| {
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
                        .min_width(0.0)
                        .fit(true)
                        .min_height(heading),
                );
            group_box.anchor = Some(Anchor::Point(Vec2::new(area.x, area.y), Vec2::ZERO));
            group_box
        })
        .collect()
}
