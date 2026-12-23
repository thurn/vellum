//! Failure messages persist until the player dismisses them or the host
//! reports another failure. The menu reserves a row for the message. During
//! play it floats at the top of the screen and gets a separate band on phones.

use game_table::words::Words;
use glam::Vec2;
use vellum_messages::Msg;

use kit_base::tokens::{color, size, space, type_style};
use kit_ui::element::{Align, Element, row, text};
use kit_ui::layout::FloatLook;
use kit_ui::widgets::button;

use crate::screens::GEAR_INSET;

/// The name of the notice's panel in the frame, which tests and the interface checks find it by.
pub const NOTICE: &str = "failure notice";

/// The label of the button that restarts a stopped game from its save.
pub const RESUME: &str = "Resume";

/// A failure the player is told about with the failure notice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    /// The game or the session thread stopped.
    GameStopped,
    /// A saved game could not be restored, so the player starts without it.
    SaveNotRestored,
    /// Writing the player's data failed. Play goes on.
    SaveFailed(SaveFailure),
    /// The saved settings could not be read, so the defaults apply.
    SettingsReset,
    /// The session refused to start the game the player asked for, so the start screen is
    /// back with its form as it was.
    GameNotStarted,
    /// The game panicked twice at the same decision; the notice offers the debug console.
    RepeatedPanic,
    /// The AI stopped answering.
    AiSilent,
    /// The client has no reachable control for the open human decision.
    SoftLocked,
    /// The host of the game this app tried to join runs another version of Vellum.
    VersionMismatch,
    /// The same, when a newer version is ready: the notice offers Update.
    VersionMismatchUpdate,
    /// The host of the game this app tried to join has no open seat.
    RoomFull,
    /// The game this app tried to join has started without it.
    GameStarted,
    /// This app lost its connection to the host's app and has not reconnected within the
    /// window. It keeps dialing, so the game view stays.
    HostLost,
    /// The endpoint of the room this app hosts did not open, so no guest can reach it yet. The
    /// room keeps trying.
    HostUnreachable,
    /// The invite of a join does not parse, or there is no saved game to rejoin.
    BadInvite,
    /// A join reached no relay.
    Offline,
    /// A join reached a relay, but the host never answered.
    NoAnswer,
}

/// What a failed write was writing and whether the disk was full, which decides what the notice
/// says.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SaveFailure {
    /// The kind of data (`journal::write_failed`'s kinds, such as `"settings"`); empty when
    /// unknown.
    pub kind: &'static str,
    /// The write failed because the disk was full or over its quota.
    pub disk_full: bool,
}

impl SaveFailure {
    /// The notice's line: what could not be saved, and the advice to check disk space only when
    /// the disk was full.
    fn text(self) -> String {
        let what = match self.kind {
            "replay" => " the game",
            "ledger" => " the game history",
            "deck" => " the deck",
            "bug" => " the bug report",
            "settings" => " settings",
            _ => "",
        };
        let advice = if self.disk_full {
            " Check disk space."
        } else {
            ""
        };
        format!("Could not save{what}.{advice}")
    }
}

impl Failure {
    /// Every failure, in declaration order.
    pub const ALL: [Self; 17] = [
        Self::GameStopped,
        Self::SaveNotRestored,
        Self::SaveFailed(SaveFailure {
            kind: "",
            disk_full: false,
        }),
        Self::SettingsReset,
        Self::GameNotStarted,
        Self::RepeatedPanic,
        Self::AiSilent,
        Self::SoftLocked,
        Self::VersionMismatch,
        Self::VersionMismatchUpdate,
        Self::RoomFull,
        Self::GameStarted,
        Self::HostLost,
        Self::HostUnreachable,
        Self::BadInvite,
        Self::Offline,
        Self::NoAnswer,
    ];

    /// The command offered in the debug console when this failure appears.
    #[must_use]
    pub fn console_suggestion(self) -> Option<&'static str> {
        match self {
            Self::RepeatedPanic => Some("rewind decision 1 --reroll"),
            Self::AiSilent => Some("abandon"),
            Self::SoftLocked => Some("decision"),
            _ => None,
        }
    }

    /// The line the notice shows.
    #[must_use]
    fn text(self, words: &Words, compact: bool) -> String {
        match self {
            Self::GameStopped => "The game stopped.".to_owned(),
            Self::SaveNotRestored => "A saved game could not be restored.".to_owned(),
            Self::SaveFailed(failure) => failure.text(),
            Self::SettingsReset => "Settings were reset.".to_owned(),
            Self::GameNotStarted => "The game could not start.".to_owned(),
            Self::VersionMismatch | Self::VersionMismatchUpdate => {
                words.format(&Msg::screen_join_version_mismatch())
            }
            Self::RoomFull => words.format(&Msg::screen_join_room_full()),
            Self::GameStarted => words.format(&Msg::screen_join_game_started()),
            Self::HostLost => words.format(&Msg::screen_join_host_lost()),
            Self::HostUnreachable => words.format(&Msg::screen_host_unreachable()),
            Self::BadInvite => words.format(&Msg::screen_join_bad_invite()),
            Self::Offline => words.format(&Msg::screen_join_offline()),
            Self::NoAnswer => words.format(&Msg::screen_join_no_answer()),
            Self::RepeatedPanic | Self::AiSilent | Self::SoftLocked => {
                if compact {
                    words.format(&Msg::screen_console_hint_gesture())
                } else {
                    words.format(&Msg::screen_console_hint_keyboard())
                }
            }
        }
    }

    fn action(self, words: &Words) -> Option<(String, Press)> {
        match self {
            Self::GameStopped => Some((RESUME.to_owned(), Press::Resume)),
            Self::VersionMismatchUpdate => {
                Some((words.format(&Msg::screen_update()), Press::Update))
            }
            _ if self.console_suggestion().is_some() => Some((
                words.format(&Msg::screen_console_open()),
                Press::OpenConsole,
            )),
            _ => None,
        }
    }

    /// The name a story's failure event gives it.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::GameStopped => "game-stopped",
            Self::SaveNotRestored => "save-not-restored",
            Self::SaveFailed(_) => "save-failed",
            Self::SettingsReset => "settings-reset",
            Self::GameNotStarted => "game-not-started",
            Self::RepeatedPanic => "repeated-panic",
            Self::AiSilent => "ai-silent",
            Self::SoftLocked => "soft-locked",
            Self::VersionMismatch => "version-mismatch",
            Self::VersionMismatchUpdate => "version-mismatch-update",
            Self::RoomFull => "room-full",
            Self::GameStarted => "game-started",
            Self::HostLost => "host-lost",
            Self::HostUnreachable => "host-unreachable",
            Self::BadInvite => "bad-invite",
            Self::Offline => "offline",
            Self::NoAnswer => "no-answer",
        }
    }

    /// The failure with this story name, if any.
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|failure| failure.name() == name)
    }
}

/// A press on the notice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    /// The panel outside its button: the notice goes away.
    Dismiss,
    /// The `Resume` button: the session resumes the game from its save, and the notice goes
    /// away.
    Resume,
    /// The `Console` button: opens the debug console, and the notice goes away.
    OpenConsole,
    /// The `Update` button: the app switches to the newer version it has ready, and the notice
    /// goes away.
    Update,
}

/// The notice's panel for `failure`, at most `max_width` points wide so it stays inside the
/// window's safe area.
#[must_use]
pub fn notice(failure: Failure, max_width: f32, words: &Words, compact: bool) -> Element {
    let compact_console = compact && failure.console_suggestion().is_some();
    let across = if compact_console {
        space::S
    } else {
        size::TIMING_REFUSAL_PADDING_X
    };
    let mut notice = row()
        .name(NOTICE)
        .background(color::TIMING_REFUSAL)
        .border((color::STAT_DOWN, 1.0))
        .radius(size::TIMING_REFUSAL_RADIUS)
        .gap(across)
        .align_items(Align::Center)
        .min_height(size::ICON_BUTTON)
        .max_width(max_width)
        .on_press(Press::Dismiss)
        .child(text(&failure.text(words, compact)).style(type_style::TIMING_REFUSAL));
    if let Some((label, press)) = failure.action(words) {
        // The button is as tall as a touch target, not a full action button, so the notice ends
        // above the opponent's phase stops in the narrowest desktop windows.
        let mut action = button(&label)
            .on_press(press)
            .height(size::ICON_BUTTON)
            .min_width(0.0)
            .shrink(0.0);
        // Keep the action label at the notice's text size so the gesture instruction has
        // enough room to wrap without crowding the table below it.
        let padding = if compact_console {
            action.style.text = type_style::TIMING_REFUSAL;
            action.style.min_width = Some(size::ICON_BUTTON);
            space::S
        } else {
            size::BUTTON_PADDING
        };
        action.style.padding = [0.0, padding, 0.0, padding];
        notice = notice.child(action);
    }
    let down = size::TIMING_REFUSAL_PADDING_Y;
    notice.style.padding = [down, across, down, across];
    notice
}

/// Failures in the menu stay in the card. The player can dismiss the
/// message without activating Resume, including with a controller.
#[must_use]
pub fn in_card(failure: Failure, close: &str, width: f32, words: &Words, compact: bool) -> Element {
    use kit_frame::frame::Role;
    use kit_ui::widgets::amethyst::Card;
    let message = text(&failure.text(words, compact))
        .style(type_style::HELP)
        .color(color::TEXT)
        .min_width(0.0)
        .grow(1.0)
        .basis(0.0);
    // The long edge of a landscape phone can still leave a narrow
    // card. Keep room for a whole word at the largest text scale.
    let action = failure.action(words);
    let stacked = action.is_some() && width < 8.0 * size::TARGET;
    let mut dismiss = row()
        .background([0; 4])
        .border(([0; 4], 0.0))
        .min_height(size::TARGET)
        .padding(space::S)
        .name(close)
        .align_items(Align::Center)
        .gap(space::S)
        .min_width(0.0)
        .on_press(Press::Dismiss)
        .child(message)
        .child(Card::close_mark());
    dismiss.role = Role::Button;
    let line = if stacked {
        kit_ui::element::column()
    } else {
        dismiss = dismiss.grow(1.0).basis(0.0);
        row().align_items(Align::Center)
    };
    let mut line = line
        .name(NOTICE)
        .gap(space::M)
        .padding(space::M)
        .child(dismiss);
    if let Some((label, press)) = action {
        line = line.child(
            button(&label)
                .radius(size::RADIUS)
                .surface(kit_base::paint::MenuSurface::Button)
                .background(color::FIELD)
                .color(color::TEXT)
                .style(type_style::CAPTION)
                .height(size::TARGET)
                .min_width(size::TARGET)
                .padding(space::M)
                .shrink(0.0)
                .on_press(press),
        );
    }
    line
}

/// The height of the band a notice of `height` takes above a phone's screen. On a phone the
/// screen's top edge is full of controls, so the notice takes a band of its own there, as the
/// frame rate readout does, and covers nothing.
#[must_use]
pub fn band(height: f32) -> f32 {
    height + 2.0 * space::S
}

/// Maximum width of a notice inside a safe area `safe_width` points wide, leaving a small
/// margin on each side.
#[must_use]
pub fn max_width(safe_width: f32) -> f32 {
    (safe_width - 2.0 * space::S).max(0.0)
}

/// Where the notice goes in a safe area spanning `safe_left..safe_left + safe_width` whose top
/// starts `safe_top` down, when it takes a band `band` high (zero off a phone): at the middle of
/// the top edge, in its band, or where the corner's gear stands from the top.
#[must_use]
pub fn look(safe_left: f32, safe_width: f32, safe_top: f32, band: f32) -> FloatLook {
    let gap = if band > 0.0 { space::S } else { GEAR_INSET };
    FloatLook {
        point: Vec2::new(safe_left + safe_width * 0.5, safe_top - band + gap),
        anchor: Vec2::new(0.5, 0.0),
        ..FloatLook::default()
    }
}
