//! The client keeps one failure visible across changes between the game
//! and the menu. Ordinary refused commands stay local to their controls.

use super::{Client, SessionCommand};
use app_screens::failure::{self, Press};
pub use app_screens::failure::{Failure, SaveFailure};
use app_screens::screens::{Screen, Sheet};
use game_table::profiles::Profile;
use kit_base::data::profiles::SlotName;
use kit_base::tokens::space;
use kit_scene::SizeClass;
use kit_ui::element::Element;
use kit_ui::element::floats;
use vellum_messages::Msg;
use vellum_protocol::protocol::Side;

impl Client {
    /// Shows the notice for `failure` in place of any notice already shown.
    pub(super) fn show_failure(&mut self, failure: Failure) {
        if matches!(
            failure,
            Failure::VersionMismatch | Failure::RoomFull | Failure::GameStarted
        ) {
            // The host refused the join.
            self.end_join();
            self.features.joining_invite = None;
        }
        // A join refused for another version offers Update while a newer one is ready.
        let failure = match failure {
            Failure::VersionMismatch if self.features.update_notice.ready => {
                Failure::VersionMismatchUpdate
            }
            failure => failure,
        };
        self.features.failure = Some(failure);
        if failure == Failure::AiSilent {
            self.take_console_reply(vellum_console::Reply::err(
                "The AI did not answer within 60 seconds.",
            ));
        }
        if let Some(command) = failure.console_suggestion() {
            self.take_console_suggestion(Some(command.to_owned()));
        }
        if self.notice_card() {
            self.cancel_menu_press();
            self.show_screen();
        } else {
            self.float_failure(failure);
            self.make_room_for_failure();
        }
    }

    fn float_failure(&mut self, failure: Failure) {
        let window = self.layout_window();
        let safe_width =
            (window.size.width - window.safe_area.left - window.safe_area.right).max(0.0);
        let compact = self.window.size_class == Some(SizeClass::Compact);
        self.layer.float(
            floats::FAILURE,
            Some(failure::notice(
                failure,
                failure::max_width(safe_width),
                &self.words,
                compact,
            )),
        );
    }

    pub(super) fn notice_card(&self) -> bool {
        self.features.screen != Screen::Game && self.menu_location().is_some()
    }

    /// A persistent failure follows a change between the game and the menu.
    /// Remove the old float before measuring the safe area for the card.
    pub(super) fn sync_failure(&mut self) {
        let Some(failure) = self.features.failure else {
            return;
        };
        let floating = self.layer.float_size(floats::FAILURE).is_some();
        if self.notice_card() == floating {
            if floating {
                self.layer.float(floats::FAILURE, None);
            } else {
                self.float_failure(failure);
            }
            self.make_room_for_failure();
        }
    }

    pub(super) fn append_notice(&self, screen: &mut Element) {
        if !self.notice_card()
            || matches!(
                self.features.sheet,
                Some(Sheet::Analytics | Sheet::BugReport)
            )
        {
            return;
        }
        let line = if let Some(failure) = self.features.failure {
            let compact = self.show.table().profile().screen_column().is_some();
            let card = kit_ui::widgets::amethyst::Card::fit(self.layout_window(), compact);
            failure::in_card(
                failure,
                &self.words.format(&Msg::screen_close_tool()),
                card.width,
                &self.words,
                compact,
            )
        } else if self.features.sheet.is_none()
            && let Some(update) = self.menu_update()
        {
            update
        } else {
            return;
        };
        kit_ui::widgets::amethyst::append_notice(screen, line);
    }

    /// The height of the band the notice takes above the screen: on a phone while it is shown,
    /// and otherwise none.
    pub(super) fn failure_band(&self) -> f32 {
        let compact = self.window.size_class == Some(SizeClass::Compact);
        (self.layer.float_size(floats::FAILURE))
            .filter(|_| compact)
            .map_or(0.0, |notice| failure::band(notice.y))
    }

    /// Lays the screen out again when the notice's band changed, and puts the notice in place.
    fn make_room_for_failure(&mut self) {
        if self.window.size_class == Some(SizeClass::Compact) {
            self.resize(self.window);
        } else {
            self.place_failure();
        }
    }

    /// Puts the notice at the middle of the screen's top edge, inside the safe area. On short
    /// desktop game screens where the notice would cover the opponent's step stops, places it
    /// centred below the opponent's life orb instead.
    pub(super) fn place_failure(&mut self) {
        let band = self.failure_band();
        let window = self.layout_window();
        let safe_width =
            (window.size.width - window.safe_area.left - window.safe_area.right).max(0.0);
        let mut look = failure::look(
            window.safe_area.left,
            safe_width,
            window.safe_area.top,
            band,
        );
        if band == 0.0
            && self.features.screen == Screen::Game
            && let Some(notice) = self.layer.float_size(floats::FAILURE)
        {
            let profile = Profile::for_window(&self.data().profiles, window);
            if let Some(steps) = game_hud::hud::steps::bounds(Side::OPPONENT, profile)
                && look.point.y + notice.y > steps.y
                && let Some(orb) = profile.slot(SlotName::PlayerOpponent)
            {
                look.point.y = orb.rect.bottom() + space::S;
            }
        }
        self.layer.set_float_look(floats::FAILURE, look);
    }

    /// Carries out a press on the notice. Either press takes the notice away.
    pub(super) fn press_failure(&mut self, press: Press) {
        let Some(failure) = self.features.failure.take() else {
            return;
        };
        if press == Press::Resume && failure == Failure::GameStopped {
            self.commands.push_back(SessionCommand::Resume);
        }
        if self.notice_card() {
            self.show_screen();
        } else {
            self.layer.float(floats::FAILURE, None);
            self.make_room_for_failure();
        }
        if press == Press::Update && failure == Failure::VersionMismatchUpdate {
            self.requests.push_back(crate::command::Request::UpdateNow);
        }
        if press == Press::OpenConsole {
            self.open_console();
        }
        self.wake = kit_frame::frame::Wake::Now;
    }
}
