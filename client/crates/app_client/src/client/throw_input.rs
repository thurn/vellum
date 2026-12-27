//! The throw screen's keys and controller: a direction moves the aim, confirm held runs
//! the speed meter and letting go throws. A button reached with Tab or a shoulder button
//! keeps confirm for itself.

use app_screens::screens::Screen;
use game_hud::prompts::throw::{Grip, Message};
use glam::Vec2;
use kit_ui::element::Action;
use kit_ui::input::{
    Input as DeviceInput, Key, KeyPhase, Nav, NavEvent, NavPhase, PadDirection, PadEvent,
};

use super::Client;
use super::nav_input::nav_of;

impl Client {
    /// Whether the throw screen is what keys and buttons act on.
    pub(super) fn throw_takes_input(&self) -> bool {
        self.features.screen == Screen::Game
            && self.features.sheet.is_none()
            && self.menu_location().is_none()
            && !self.console_open()
            && !self.bug_open()
            && self.features.throw_open()
    }

    /// Takes `key` if the throw screen uses the navigation action bound to it.
    pub(super) fn throw_key(&mut self, key: Key) -> bool {
        if !self.throw_takes_input() {
            return false;
        }
        // The key that started the meter ends it, whatever modifiers are held by then.
        if key.phase == KeyPhase::Up && self.features.throw_charge_key == Some(key.code) {
            self.features.throw_charge_key = None;
            return self.throw_nav(Nav::Confirm, NavPhase::Up);
        }
        let nav = self
            .rebinds()
            .action_for_key(self.nav_context(), &key, self.mac())
            .and_then(nav_of);
        let phase = match key.phase {
            KeyPhase::Down => NavPhase::Down,
            KeyPhase::Repeat => NavPhase::Repeat,
            KeyPhase::Up => NavPhase::Up,
        };
        let taken = nav.is_some_and(|nav| self.throw_nav(nav, phase));
        if taken && nav == Some(Nav::Confirm) && phase == NavPhase::Down {
            self.features.throw_charge_key = Some(key.code);
        }
        taken
    }

    /// Takes a navigation action or a controller event the throw screen uses.
    pub(super) fn throw_event(&mut self, event: &DeviceInput) -> bool {
        if !self.throw_takes_input() {
            return false;
        }
        let button = |name| {
            self.rebinds()
                .action_for_button(self.nav_context(), name)
                .and_then(nav_of)
        };
        let (nav, phase) = match *event {
            DeviceInput::Nav(NavEvent { action, phase }) => (Some(action), phase),
            DeviceInput::Pad(PadEvent::Down(pressed)) => (button(pressed.name()), NavPhase::Down),
            DeviceInput::Pad(PadEvent::Up(pressed)) => (button(pressed.name()), NavPhase::Up),
            DeviceInput::Pad(PadEvent::Move(moved)) => (
                Some(match moved.direction {
                    PadDirection::Up => Nav::Up,
                    PadDirection::Down => Nav::Down,
                    PadDirection::Left => Nav::Left,
                    PadDirection::Right => Nav::Right,
                }),
                moved.phase,
            ),
            _ => return false,
        };
        nav.is_some_and(|nav| self.throw_nav(nav, phase))
    }

    fn throw_nav(&mut self, nav: Nav, phase: NavPhase) -> bool {
        let charging = self.features.throw_state().charging();
        let direction = match nav {
            Nav::Up => Vec2::NEG_Y,
            Nav::Down => Vec2::Y,
            Nav::Left => Vec2::NEG_X,
            Nav::Right => Vec2::X,
            Nav::Confirm => return self.throw_confirm(phase),
            Nav::Cancel if charging && phase == NavPhase::Down => {
                self.cancel_charge();
                return true;
            }
            _ => return false,
        };
        let Some(grip) = self.throw_grip() else {
            return false;
        };
        if phase != NavPhase::Up {
            self.hide_focus();
            let layout = grip.layout(
                self.show.table().profile(),
                self.data().pointer.throw,
                self.settings.font_scale.factor(),
            );
            self.dispatch(&Action::new(Message::Aim(grip, layout, direction)));
        }
        true
    }

    fn throw_confirm(&mut self, phase: NavPhase) -> bool {
        let charging = self.features.throw_state().charging();
        if phase != NavPhase::Down {
            if charging && phase == NavPhase::Up {
                let mat = self.throw_grip();
                if let Some(grip) = mat {
                    let layout = grip.layout(
                        self.show.table().profile(),
                        self.data().pointer.throw,
                        self.settings.font_scale.factor(),
                    );
                    let now = self.table_time(self.now);
                    self.dispatch(&Action::new(Message::Loose(layout, now)));
                }
            }
            return charging;
        }
        // A shown focus on one of the screen's buttons means confirm presses it.
        let open = self.features.layer_open;
        let pressing_a_button = self.focus_shown()
            && self
                .layer
                .focused_press(open)
                .is_some_and(|action| !matches!(action.downcast_ref(), Some(Message::Grab(_))));
        let Some(grip) = self.throw_grip().filter(|_| !pressing_a_button) else {
            return false;
        };
        let layout = grip.layout(
            self.show.table().profile(),
            self.data().pointer.throw,
            self.settings.font_scale.factor(),
        );
        let now = self.table_time(self.now);
        self.dispatch(&Action::new(Message::Charge(grip, layout, now)));
        true
    }

    pub(super) fn cancel_charge(&mut self) {
        if self.features.throw_state().charging() {
            self.dispatch(&Action::new(Message::Cancel));
        }
    }

    /// What the screen's pickup button would pick up, while it can be.
    fn throw_grip(&self) -> Option<Grip> {
        let grab = |action: &Action| match action.downcast_ref() {
            Some(&Message::Grab(grip)) => Some(grip),
            _ => None,
        };
        let ids = self.layer.ids_pressing(|action| grab(action).is_some());
        ids.first()
            .and_then(|&id| self.layer.press_of(id))
            .and_then(grab)
    }
}
