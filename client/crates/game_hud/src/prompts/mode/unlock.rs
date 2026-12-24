//! The buttons that unlock a door of a Room, over the Room on the table. MTG Arena opens one
//! button there, "Unlock", with the Room and the lands that will pay in view (`0f6xcsv1cA8` 43:00).
//! With two doors to unlock each button has the name of its half and stands on that half's side of
//! the Room's middle.

use glam::Vec2;
use kit_base::tokens::{size, space};
use kit_ui::element::{Align, Anchor, AnchorTarget, Element, LayerDepth, row};
use vellum_protocol::prompt::{ButtonKind, PromptButton, PromptView, ShapeBody};

use crate::hud::HudIn;
use crate::prompts::{bar, unlocks_beside};
use kit_frame::frame::ElementId;

/// The name of the row of buttons.
const DOORS: &str = "doors";

/// The buttons over the Room that `prompt` is about, or `None` where it asks anything else.
pub(super) fn buttons(prompt: &PromptView, input: &HudIn<'_>) -> Option<Element> {
    if !unlocks_beside(prompt) {
        return None;
    }
    let ShapeBody::Mode { about, .. } = &prompt.body else {
        return None;
    };
    let room = about.first()?;
    let doors: Vec<&PromptButton> = (prompt.buttons.iter())
        .filter(|button| button.kind == ButtonKind::Unlock)
        .collect();
    let target = input.profile.data().checks.target_points;
    // Buttons of one width put the gap between them over the middle of the Room.
    #[expect(clippy::cast_precision_loss, reason = "a Room has two doors")]
    let count = doors.len() as f32;
    let gaps = space::S * (count - 1.0);
    let safe = input.window.safe_area;
    let (left, right) = (
        safe.left + space::S,
        input.window.size.width - safe.right - space::S,
    );
    let width = (size::UNLOCK_WIDTH * input.font_scale).min((right - left - gaps) / count);
    let mut over = row()
        .name(DOORS)
        .gap(space::S)
        .align_items(Align::Center)
        .children(doors.into_iter().map(|door| {
            bar::action_button(door, input.words, false)
                .min_width(0.0)
                .width(width)
                .padding(space::S)
                .fit(true)
                .height(size::UNLOCK_HEIGHT.max(target))
        }));
    let node = ElementId(u32::from(room.0));
    // A phone's table reaches the edges of its window, where the buttons move in to stay whole.
    let resting = input.placement_scene.and_then(|scene| scene.bounds(node));
    over.anchor = Some(match resting {
        Some(card) => {
            let half = f32::midpoint(width * count, gaps);
            let middle = (card.x + card.width / 2.0).clamp(left + half, right - half);
            Anchor::Point(Vec2::new(middle, card.y - space::S), Vec2::new(0.5, 1.0))
        }
        None => Anchor::Above(AnchorTarget::Node(node), space::S),
    });
    over.layer_depth = LayerDepth::AboveCards;
    Some(over)
}
