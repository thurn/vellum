//! Dispatches messages received from the flat layer and the client's own controls.

use super::Client;
use game_hud::hud::companion::Message;
use game_hud::hud::counts::players::PagerMessage;
use kit_ui::element::Action;
use kit_ui::layout::DismissMenu;
use vellum_protocol::prompt::{ButtonId, Click};

impl Client {
    /// Carries a flat-layer message to the feature that handles it.
    pub fn dispatch(&mut self, action: &Action) {
        if let Some(changed) = self.route_feature(action) {
            if changed {
                self.show_screen();
                self.wake = kit_frame::frame::Wake::Now;
            }
        } else if let Some(message) = action.downcast_ref::<Message>() {
            match *message {
                Message::Inspect(side) => self.features.companion_inspected = Some(side),
                Message::Close => self.features.companion_inspected = None,
                Message::Take { decision, index }
                    if self.features.prompts.decision() == Some(decision) =>
                {
                    self.features.companion_inspected = None;
                    self.click(Click::Button {
                        button: ButtonId::Option { index },
                    });
                }
                Message::Take { .. } => return,
            }
            self.show_screen();
            self.wake = kit_frame::frame::Wake::Now;
        } else if let Some(&PagerMessage::Focus(side)) = action.downcast_ref::<PagerMessage>() {
            self.focus_opponent(side);
        } else if let Some(&game_hud::hud::waiting::Message::LetAgentPlay(seat)) =
            action.downcast_ref::<game_hud::hud::waiting::Message>()
        {
            self.features.room.hand(seat);
            (self.commands).push_back(super::SessionCommand::LetAgentPlay(seat));
            self.show_screen();
            self.wake = kit_frame::frame::Wake::Now;
        } else if let Some(&game_hud::hud::waiting::Message::OpenSeat(seat)) =
            action.downcast_ref::<game_hud::hud::waiting::Message>()
        {
            self.reopen_seat(seat);
            self.show_screen();
            self.wake = kit_frame::frame::Wake::Now;
        } else if let Some(&press) = action.downcast_ref::<app_screens::failure::Press>() {
            self.press_failure(press);
        } else if action.downcast_ref::<DismissMenu>().is_some() {
            self.dismiss_menu();
            self.wake = kit_frame::frame::Wake::Now;
        } else if let Some(&super::bug_hint::Message::Dismiss) =
            action.downcast_ref::<super::bug_hint::Message>()
        {
            self.dismiss_bug_hint(true);
            self.wake = kit_frame::frame::Wake::Now;
        } else if let Some(&super::update_notice::Message::Open) =
            action.downcast_ref::<super::update_notice::Message>()
        {
            self.open_available_update();
        }
    }

    /// Asks the session to open the seat of the disconnected guest in `seat` (the Open seat
    /// button, and the console's `reopen-seat`).
    pub fn reopen_seat(&mut self, seat: u8) {
        (self.commands).push_back(super::SessionCommand::ReopenSeat(seat));
    }

    /// Shows opponent `side`'s board on the phone pager (`Show::choose_focus`), as a press on
    /// their badge or a swipe across the top half of the table does.
    pub(super) fn focus_opponent(&mut self, side: vellum_protocol::protocol::Side) {
        if self.show.choose_focus(side) {
            self.show_screen();
            self.wake = kit_frame::frame::Wake::Now;
        }
    }

    pub(super) fn set_slider(&mut self, press: &Action, rect: kit_ui::input::Rect, x: f32) {
        use app_screens::screens::{slider_level, slider_to};
        if let Some(&scroll) = press.downcast_ref::<game_hud::prompts::slider::ScrollTray>() {
            self.routes.scrolling.cancel();
            let offset = scroll.offset_at(x, rect);
            self.apply_scroll(
                super::scrolling::Target::Tray(scroll.grid),
                glam::Vec2::X * offset,
            );
            return;
        }
        let to = kit_ui::widgets::level_at(x, rect.x, rect.width);
        if slider_level(press).is_some_and(|level| level != to)
            && let Some(action) = slider_to(press, to)
        {
            self.dispatch(&action);
        }
    }

    /// Closes the open context menu or dropdown list, as a press outside it or Escape does.
    pub(super) fn dismiss_menu(&mut self) {
        if let Some(toggle) = self.layer.popup_toggle() {
            self.dispatch(&toggle);
            return;
        }
        if self.features.start_dropdown_open() {
            self.update_start(&app_screens::screens::start::Message::CloseDropdown);
            self.show_screen();
        }
    }
}
