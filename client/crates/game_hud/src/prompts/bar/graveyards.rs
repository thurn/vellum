//! The tabs of a browser that shows one zone at a time: a chooser that targets cards in either
//! graveyard, or a choice of cards from a library and a graveyard.

use glam::Vec2;
use kit_base::data::profiles::{SizeClass, SlotName};
use kit_base::tokens::{size, space};
use kit_ui::element::{Anchor, Element, LayerDepth, column, row};
use kit_ui::widgets::{button, primary};
use vellum_protocol::prompt::{ButtonId, PromptView};

use super::Message;

/// The name of the row of tabs that switches the prompt's browser between graveyards.
pub const ZONE_TABS: &str = "zone tabs";
use crate::hud::HudIn;

/// The bottom of the row of tabs on a phone, where the question of a prompt that has them stands
/// between that row and the viewer's life total.
pub(super) fn tabs_bottom(prompt: &PromptView, input: &HudIn<'_>) -> Option<f32> {
    let data = input.profile.data();
    (data.size_class == SizeClass::Compact
        && (prompt.buttons.iter()).any(|b| matches!(b.id, ButtonId::ShowZone { .. })))
    .then(|| input.profile.slot(SlotName::PromptGraveyards))
    .flatten()
    .map(|slot| slot.rect.y + data.checks.target_points)
}

pub(super) fn tabs(prompt: &PromptView, input: &HudIn<'_>) -> Option<Element> {
    let active = prompt.from?;
    let mut buttons = prompt
        .buttons
        .iter()
        .filter_map(|button_view| {
            let ButtonId::ShowZone { player, zone } = button_view.id else {
                return None;
            };
            Some((button_view, player == active.player && zone == active.zone))
        })
        .peekable();
    buttons.peek()?;

    let slot = input.profile.slot(SlotName::PromptGraveyards)?.rect;
    let compact = input.profile.data().size_class == SizeClass::Compact;
    let floating = input.profile.data().hud.floating_prompt;
    let gap = space::S;
    // Phones use the 40-point touch target, as "View Battlefield" does, so landscape tabs clear the fan.
    let target = input.profile.data().checks.target_points;
    let height = target.max(if compact { 0.0 } else { size::BUTTON_HEIGHT });
    let width = if compact {
        (slot.width - gap) / 2.0
    } else {
        slot.width
    };
    let group = if compact { row() } else { column() };
    let mut tabs = group
        .name(ZONE_TABS)
        .gap(gap)
        .children(buttons.map(|(tab, selected)| {
            let widget = if selected { primary } else { button };
            let label = input.words.format(&tab.label);
            let mut tab_button = widget(&label)
                .min_height(height)
                .width(width)
                .min_width(0.0)
                .enabled(tab.enabled)
                .on_press(Message::Button(tab.id));
            tab_button.style.height = None;
            tab_button.style.padding = [0.0, gap, 0.0, gap];
            if let Some(metrics) = floating {
                // Keep both words readable when the stack leaves room for a narrow tab.
                // Enlarged text shrinks until the longest word fits on a line, but never under
                // the least text size the phone allows.
                let room = width - 2.0 * gap;
                let longest = (label.split_whitespace())
                    .map(|word| metrics.text_width(word, metrics.button_text * input.font_scale))
                    .fold(room, f32::max);
                let least = input.profile.data().checks.text_points.unwrap_or(0.0)
                    / input.font_scale.max(1.0);
                tab_button.style.text.size = (metrics.button_text * room / longest).max(least);
                tab_button.style.fit = false;
                // Two lines of this text fit in the tab; a longer translation ends in an
                // ellipsis instead of wrapping past the tab's top and bottom edges.
                tab_button = tab_button.line_clamp(2);
            }
            tab_button
        }));
    let (y, aligned) = if compact {
        (slot.y, 0.0)
    } else {
        (slot.y + slot.height / 2.0, 0.5)
    };
    tabs.anchor = Some(Anchor::Point(Vec2::new(slot.x, y), Vec2::new(0.0, aligned)));
    tabs.layer_depth = LayerDepth::AboveCards;
    Some(tabs)
}
