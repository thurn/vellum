//! The damage Done will assign, on the creatures that receive it. Keep the
//! cards themselves tappable through the numbers.

use crate::hud::HudIn;
use crate::hud::anchors::anchor_target;
use glam::Vec2;
use kit_base::tokens::{color, space, type_style};
use kit_ui::element::{Anchor, Element, TextAlign, text};
use vellum_messages::Msg;
use vellum_protocol::prompt::{PromptView, Purpose, ShapeBody};

/// Exact-number questions have their own controls. A lethal pick toggles
/// on the card, including when the player has already spent all the damage.
pub(in crate::prompts) fn instruction(prompt: &PromptView) -> Option<Msg> {
    let ShapeBody::Pick { picked, .. } = &prompt.body else {
        return None;
    };
    if !prompt.is(Purpose::CombatDamage) {
        return None;
    }
    Some(if !picked.is_empty() {
        Msg::hud_damage_revise()
    } else if prompt.buttons.iter().any(|button| button.enabled) {
        Msg::hud_damage_optional()
    } else {
        Msg::hud_damage_pick()
    })
}

pub(super) fn view(prompt: &PromptView, _input: &HudIn<'_>, bar: Element) -> Element {
    bar.children(prompt.combat_shares.iter().map(|share| {
        let amount = share.amount.to_string();
        // Equal amounts are valid. The probe name also identifies the recipient.
        let name = format!("{amount} ({})", share.on);
        let mut label = text(&amount)
            .name(&name)
            .style(type_style::TITLE)
            .text_align(TextAlign::Center)
            .background(color::PANEL)
            .radius(space::S)
            .padding(space::S)
            .passes(true);
        label.anchor = Some(Anchor::Object(anchor_target(share.on), Vec2::splat(0.5)));
        label
    }))
}
