//! Editor cards are flat controls. Keep their press action until a tap, a scroll
//! or a drop wins the gesture, without picking up a card from the table below.

use super::{
    Action, Button, Client, Control, PointerPhase, PointerTarget, ScenePoint, TouchHold,
    TouchPolicy,
};
use game_hud::screens::game_over::{CardPreview, Message, Pile};
use vellum_protocol::match_play::{MatchId, MatchPhase};

pub(in crate::client) struct Pickup {
    version: (MatchId, u32),
    from: Pile,
    at: Option<glam::Vec2>,
}

pub(super) fn policy(flat: Option<&PointerTarget>) -> Option<TouchPolicy> {
    let flat = flat?;
    let (action, true) = flat.press.as_ref()? else {
        return None;
    };
    let Message::MoveCopy { .. } = action.downcast_ref()? else {
        return None;
    };
    Some(TouchPolicy {
        hold: TouchHold::Quick,
        // In a scrolling column a quick swipe belongs to the viewport.
        delayed_pickup: flat
            .scroller
            .is_some_and(|(_, view)| view.axes() != glam::Vec2::ZERO),
    })
}

impl Client {
    fn break_version(&self) -> Option<(MatchId, u32)> {
        let view = self.show.shown()?.view.match_view.as_ref()?;
        (view.phase == MatchPhase::Sideboarding
            && !view.readiness.you
            && self.features.sheet.is_none())
        .then_some((view.match_id, view.game_number))
    }

    pub(super) fn clear_copy(&mut self) {
        self.dispatch(&Action::new(Message::Preview(None)));
    }

    pub(super) fn inspect_copy(&mut self) -> bool {
        let Control::Sideboard(pickup) = &self.routes.control else {
            return false;
        };
        let Some(Message::MoveCopy { name, .. }) =
            self.routes.action.as_ref().and_then(Action::downcast_ref)
        else {
            return false;
        };
        if self.break_version() == Some(pickup.version) {
            self.show_copy(name.clone(), None);
        }
        true
    }

    fn show_copy(&mut self, name: String, drag: Option<(glam::Vec2, Pile)>) {
        self.dispatch(&Action::new(Message::Preview(Some(CardPreview {
            name,
            drag,
        }))));
    }

    pub(super) fn sideboard_point(&mut self, point: &ScenePoint) -> bool {
        let pointer = point.pointer;
        if matches!(self.routes.control, Control::ReadingCopy) {
            if matches!(
                pointer.phase,
                PointerPhase::Up | PointerPhase::Cancel | PointerPhase::Leave
            ) {
                self.end_control();
            }
            return true;
        }
        if pointer.phase == PointerPhase::Down
            && let Some(Message::MoveCopy { name, from }) =
                point.action().and_then(Action::downcast_ref)
            && let Some(version) = self.break_version()
        {
            if pointer.button == Button::Secondary && matches!(self.routes.control, Control::None) {
                self.routes.control = Control::ReadingCopy;
                self.show_copy(name.clone(), None);
                return true;
            }
            if pointer.button == Button::Primary {
                self.routes.control = Control::Sideboard(Pickup {
                    version,
                    from: *from,
                    at: None,
                });
            }
            return false;
        }
        let Control::Sideboard(pickup) = &self.routes.control else {
            return false;
        };
        if !point.captured {
            return false;
        }
        if self.break_version() != Some(pickup.version) {
            self.cancel_interaction();
            return true;
        }
        let Some(drag) = point.drag else { return false };
        let to = pickup.from.other();
        self.suppress_press();
        if !drag.pickup_ready {
            // Up can be the first event past the threshold. Never turn it into a tap.
            return pointer.phase == PointerPhase::Up;
        }
        self.routes.scrolling.cancel();
        if let Control::Sideboard(pickup) = &mut self.routes.control {
            pickup.at = Some(pointer.position);
        }
        if pointer.phase == PointerPhase::Up {
            self.put_down();
        } else if let Some(Message::MoveCopy { name, .. }) =
            self.routes.action.as_ref().and_then(Action::downcast_ref)
        {
            self.show_copy(name.clone(), Some((pointer.position, to)));
        }
        true
    }

    /// Confirm and release consume the same capture, even on a missed drop.
    pub(in crate::client) fn put_copy_down(&mut self) -> bool {
        let Control::Sideboard(pickup) = &self.routes.control else {
            return false;
        };
        let destination = self
            .layer
            .screen_element(pickup.from.other().region())
            .and_then(|id| self.layer.element_rect(id));
        let dropped = self.break_version() == Some(pickup.version)
            && pickup
                .at
                .zip(destination)
                .is_some_and(|(at, area)| area.contains(at));
        let action = self.routes.action.take();
        self.cancel_interaction();
        if dropped && let Some(action) = action {
            self.dispatch(&action);
        }
        true
    }
}
