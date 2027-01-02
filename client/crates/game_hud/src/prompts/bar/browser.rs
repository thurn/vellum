//! The prompt bar while its card browser is put aside.

use game_table::table::tray_boxes;
use glam::{Vec2, Vec3};
use kit_base::data::profiles::{PlayerSlot, SlotName};
use kit_base::tokens::{color, shadow, size, space, type_style};
use kit_ui::element::{Anchor, Element, LayerDepth, TextAlign, holder, text};
use kit_ui::input::Rect;
use kit_ui::widgets::{button, primary};
use vellum_messages::Msg;
use vellum_protocol::prompt::{PromptView, Purpose};
use vellum_protocol::protocol::Side;
use vellum_protocol::script::Subject;

use super::Message;
use crate::hud::HudIn;
use crate::hud::placement_scene::Group;
use crate::prompts::{Piles, has_browser};

pub(super) fn toggle(prompt: &PromptView, input: &HudIn<'_>) -> Option<Element> {
    if !has_browser(prompt) {
        return None;
    }
    let slot = place(prompt, input)?;
    // The chooser's upper-right button changes its label when pressed (3SEgIYXJgdQ 8:40.9,
    // 9-iWvWANENU 34:27.7, 6aai5sMxV1o 4:33.4).
    let toggle = if input.browser_hidden {
        primary(&input.words.format(&Msg::hud_remaining_view_browser()))
    } else {
        button(&input.words.format(&Msg::hud_game_over_view_battlefield()))
    }
    .on_press(Message::ToggleBrowser);
    let mut toggle = fitted(toggle, slot.width, slot.height, input);
    toggle.anchor = Some(Anchor::Point(Vec2::new(slot.x, slot.y), Vec2::ZERO));
    toggle.layer_depth = LayerDepth::AboveCards;
    Some(toggle)
}

/// Keep the life total and its counter badges readable while the player can select them.
fn clear_of_marked(prompt: &PromptView, input: &HudIn<'_>, area: Rect) -> f32 {
    let mut top = area.y;
    for mark in &prompt.marks {
        let Subject::Player { player } = mark.on else {
            continue;
        };
        let Some(slot) = input.profile.player_slot(PlayerSlot::Player, player) else {
            continue;
        };
        if kit_scene::hit::intersection(slot.rect, area).is_some() {
            top = top.max(slot.rect.bottom() + space::S);
        }
        // On phones the opponent's counters start below and to the right of the orb.
        // Reserve their row even when the button clears the orb itself.
        if player != Side::YOU && input.profile.bands().is_some() {
            let offset = input.profile.data().play.life.counter_offsets[1];
            let centre = slot.rect.centre() + Vec2::from_array(offset);
            let radius = size::PLAYER_COUNTER_WIDTH / 2.0;
            if area.right() > centre.x - radius && top + area.height > centre.y - radius {
                top = top.max(centre.y + radius + space::S);
            }
        }
    }
    top
}

/// The browser toggle sits above the desktop card tray and below the phone pager's opponent
/// badges. The opponent's hand stays visible above it on an upright phone and beside it on a
/// phone held sideways.
pub(super) fn place(prompt: &PromptView, input: &HudIn<'_>) -> Option<Rect> {
    let mut slot = input.profile.slot(SlotName::PromptBrowser)?.rect;
    // A phone held sideways has no room under the opponent's hand, so the toggle stands left
    // of its cards, between them and the life total. The phone pager draws no opponent hand.
    if input.pager.is_none()
        && let Some(banded) = input.profile.data().table.banded
        && let Some(room) = banded.opponent_hand.toggle
    {
        let window = input.window;
        let (hand, _) = (banded.opponent_hand).fan(window.size.width, window.safe_area.right);
        let right = slot.right().min(hand - space::S);
        slot.x = (right - slot.width).max(window.size.width / 2.0 + room.past_middle);
        slot.width = right - slot.x;
    }
    let height = slot.height.max(input.profile.data().checks.target_points);
    // On the shortest desktop windows the scaled card tray reaches into the slot's fixed
    // upper-right inset. Lift the toggle above the tray so it clears the tray cards without
    // moving larger windows where the slot already sits to the tray's right.
    let mut y = slot.y;
    if input.profile.data().hud.floating_prompt.is_none() {
        let (tray, _) = input.profile.tray().on_window(input.window.size);
        if slot.x < tray.right() + space::S && y + height > tray.y {
            y = (tray.y - height - space::S).max(input.window.safe_area.top + space::S);
        }
    }
    // The phone's line for the opponent's companion stands where the toggle would, and is pressed
    // too, so the toggle stands over it instead, on the opponent's hand.
    if input.profile.data().hud.floating_prompt.is_some()
        && input
            .view
            .is_some_and(|view| view.players.at(Side::OPPONENT).companion.is_some())
        && let Some(line) = input.profile.companion(Side::OPPONENT)
        && kit_scene::hit::intersection(line, Rect { y, height, ..slot }).is_some()
    {
        y = line.y - height;
    }
    // Only badges across the toggle's width push it down. A short strip ends to its left,
    // so moving below it would put the toggle over the tray headings at larger text sizes.
    let pager_foot = input.pager.and_then(|pager| {
        (pager.badges.iter())
            .filter(|(side, badge)| {
                *side != Side::YOU
                    && badge.right() + space::S > slot.x
                    && badge.x < slot.right() + space::S
            })
            .map(|(_, badge)| badge.y + badge.height * input.font_scale.max(1.0))
            .reduce(f32::max)
    });
    if let Some(foot) = pager_foot {
        y = y.max(foot + space::S);
    }
    // The phone pager stands a shown opponent's commander beside the badges, where it reaches
    // lower than they do, so the toggle moves below the cards it would cover. Once below the
    // menu button, it slides to the window's right edge so it stays clear of the card tray.
    if input.pager.is_some()
        && let Some(scene) = input.placement_scene
    {
        for card in scene.group(Group::TheirFans) {
            if kit_scene::hit::intersection(card, Rect { y, height, ..slot }).is_some() {
                y = card.bottom() + space::S;
            }
        }
        if let Some(menu) = input.profile.slot(SlotName::Menu)
            && y >= menu.rect.bottom() + space::S
        {
            slot.x = slot.x.max(menu.rect.right() - slot.width);
            // The phone's Phase button sits directly under Menu; drop below it too so the
            // toggle clears both the corner buttons and the card tray.
            let phase_bottom = menu.rect.bottom() + space::S + menu.rect.height;
            if slot.right() > menu.rect.x && y < phase_bottom + space::S {
                y = phase_bottom + space::S;
            }
        }
    }
    let mut area = Rect { y, height, ..slot };
    area.y = clear_of_marked(prompt, input, area);
    Some(clear_of_owner_boxes(prompt, input, area))
}

/// A pick that says whose each card is draws a box round each player's cards, which reaches
/// past the card tray. The toggle starts right of the boxes in its row.
fn clear_of_owner_boxes(prompt: &PromptView, input: &HudIn<'_>, mut area: Rect) -> Rect {
    if let Some(held) = Piles::of(prompt).filter(|_| !prompt.tray_groups.is_empty()) {
        let size = input.window.size;
        for owned in tray_boxes(&held.held(None), input.profile.tray(), size) {
            if kit_scene::hit::intersection(owned, area).is_some() {
                let right = area.right();
                area.x = owned.right() + space::S;
                area.width = right - area.x;
            }
        }
    }
    area
}

/// `widget` sized `width` by `height`, its label kept readable in the narrow phone slot.
pub(super) fn fitted(widget: Element, width: f32, height: f32, input: &HudIn<'_>) -> Element {
    let mut widget = widget.width(width).min_width(0.0).height(height);
    widget.style.padding = [0.0, space::S * 2.0, 0.0, space::S * 2.0];
    if let Some(metrics) = input.profile.data().hud.floating_prompt {
        // Keep a two-word label readable inside the narrow phone slot instead of shrinking it
        // to one line below `checks.text_points`: two lines at two thirds of `button_text` fit
        // the slot height, with an ellipsis for longer translations.
        widget.style.text.size = metrics.button_text * (2.0 / 3.0); // scene-literals: 3.0 gives two readable lines room in the button.
        widget.style.fit = false;
        widget = widget.line_clamp(2);
    }
    widget
}

pub(super) fn battlefield(prompt: &PromptView, input: &HudIn<'_>) -> Element {
    let instruction = (prompt.is(Purpose::ExileCost)
        || prompt.is(Purpose::ExileOtherCost)
        || prompt.is(Purpose::Process)
        || prompt.is(Purpose::ForageCost)
        || prompt.is(Purpose::Forage)
        || (prompt.is(Purpose::CostChoice) && super::super::holds_up(prompt)))
    .then(|| instruction(prompt, input));
    holder()
        .name(super::NAME)
        .children(toggle(prompt, input))
        .children(instruction)
}

/// The exile cost keeps its instruction across the table while its chooser is put aside
/// (9-iWvWANENU 34:28.0). Other browsers hide their heading and subtitle while put aside.
fn instruction(prompt: &PromptView, input: &HudIn<'_>) -> Element {
    let (area, y) = input.profile.slot(SlotName::Phase).map_or_else(
        || {
            let y = input
                .profile
                .layout()
                .fit(input.window)
                .to_screen(Vec3::ZERO)
                .y;
            (crate::prompts::stage_rect(input), y)
        },
        |s| (s.rect, s.rect.y + s.rect.height / 2.0),
    );
    let acting_for = input.view.is_some_and(super::acting_for);
    let subtitle = input.words.format(&prompt.subtitle);
    let words = if subtitle.is_empty() {
        super::title(prompt, input.words, acting_for)
    } else if acting_for {
        input
            .words
            .format(&vellum_messages::Msg::hud_for_opponent_asks(
                prompt.subtitle.clone(),
            ))
    } else {
        subtitle
    };
    let mut label = text(&words)
        .style(type_style::BODY)
        .color(color::QUESTION_TITLE)
        .text_align(TextAlign::Center)
        .drop_shadow(shadow::QUESTION_TITLE.to_vec())
        .max_width(area.width)
        .passes(true);
    label.anchor = Some(Anchor::Point(
        Vec2::new(area.x + area.width / 2.0, y),
        Vec2::splat(0.5),
    ));
    label
}
