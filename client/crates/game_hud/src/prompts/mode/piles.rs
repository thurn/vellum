//! Two piles of which the player chooses one, Arena's "Select a pile" (`QPaMM489gGE 1:01:24`):
//! the tray holds the piles up (`TrayKind::Choice`), and with each stand its label and its own
//! "Choose" button (`TraySpace::choose_controls`). The buttons share their words, so their elements are named "choose pile 1"
//! and "choose pile 2".

use glam::Vec2;
use kit_base::tokens::{color, size, space};
use kit_ui::element::{Align, Anchor, Element, Justify, TextAlign, column, row, text};
use vellum_protocol::prompt::{ButtonId, Pile, PromptView};

use crate::hud::HudIn;
use crate::prompts::{Piles, bar, split};
use game_table::table::{ChooseAt, tray_boxes};

/// What the element tree calls each pile's box, its button, and the two under the box together.
/// None of these is drawn.
const NAMES: [[&str; 3]; 2] = [
    ["pile 1", "choose pile 1", "under pile 1"],
    ["pile 2", "choose pile 2", "under pile 2"],
];

pub(super) fn view(prompt: &PromptView, piles: &[Pile], input: &HudIn, bar: Element) -> Element {
    let Some(held) = Piles::of(prompt) else {
        return bar;
    };
    let tray = input.profile.tray();
    let per_point = tray.stage_height / input.window.size.height;
    let boxes = tray_boxes(&held.held(None), tray, input.window.size);
    let style = split::label(input);
    let buttons =
        (prompt.buttons.iter()).filter(|button| matches!(button.id, ButtonId::Option { .. }));
    let shown = piles.iter().zip(buttons).zip(boxes).zip(NAMES);
    bar.children(shown.flat_map(
        |(((pile, button), area), [edge_name, choose, under_name])| {
            let mut edge = row()
                .name(edge_name)
                .width(area.width)
                .height(area.height)
                .border((color::TRAY_PILE_RIM, size::TRAY_PILE_BORDER))
                .radius(size::TRAY_PILE_RADIUS)
                .passes(true);
            edge.anchor = Some(Anchor::Point(Vec2::new(area.x, area.y), Vec2::ZERO));
            let controls = tray.choose_controls(area, input.window.size);
            let in_row = tray.choose_at() == ChooseAt::UnderInRow;
            let width = if in_row {
                controls.width / 3.0 // scene-literals: 3.0 clears the life total.
            } else {
                size::BUTTON_WIDTH.min(controls.width - space::S)
            };
            let label = text(&input.words.format(&pile.label))
                .style(style)
                .color(color::HEADING)
                .text_align(TextAlign::Center);
            let mut button = bar::action_button(button, input.words, false)
                .name(choose)
                .min_width(0.0)
                .width(width)
                .height(tray.choose_button);
            button.style.padding = [0.0, space::S, 0.0, space::S];
            let under = if in_row {
                row()
                    .justify_content(Justify::SpaceBetween)
                    .child(label.width(controls.width / 2.0))
            } else {
                column()
                    .justify_content(Justify::Center)
                    .child(label.width(controls.width).height(tray.heading / per_point))
            };
            let mut under = under
                .name(under_name)
                .align_items(Align::Center)
                .width(controls.width)
                .height(controls.height)
                .child(button);
            under.anchor = Some(Anchor::Point(Vec2::new(controls.x, controls.y), Vec2::ZERO));
            [edge, under]
        },
    ))
}
