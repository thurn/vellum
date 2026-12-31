//! The controls that the autoplayer, its completer and the soft-lock probe know by name, each
//! named from the same source the client draws it from.
//!
//! These probes skip some controls (Concede, the log toggle) and press others on purpose (Undo,
//! the settings sheet's close button). They used to match English labels written out by hand.
//! When the client reworded or replaced a control, the old label matched nothing and no test
//! noticed: "Quit" and "Leave table" stayed on the never-pressed list after those buttons became
//! "Quit Game" and "Leave". A probe that stops recognizing a control fails seeds of every deck,
//! for example as a soft lock in a sheet it no longer closes. Here each control's name is the
//! client's own message (`vellum_messages::Msg`), formatted in English, or the constant its view
//! names it with. A rewording changes both, and a removed message no longer compiles.

use game_hud::hud::{log, phase};
use game_table::words::{Words, english};
use vellum_messages::Msg;

/// A control that a probe recognizes by its name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Control {
    Cancel,
    /// The button that closes the settings card, the game menu or a pile viewer.
    Close,
    Concede,
    /// The opener of the console, on the notice of a failure.
    Console,
    Done,
    /// The game over screen's button that leaves the table.
    Leave,
    /// The button that opens the game menu in a game.
    Menu,
    /// Both New Game buttons: the start screen's and the game over screen's.
    NewGame,
    /// The button that opens the phase-stop drawer.
    Phase,
    /// The link that opens the privacy policy in the browser.
    PrivacyPolicy,
    QuitGame,
    ReportBug,
    ReturnToGame,
    /// The button that opens the settings card: the game menu's, and the start screen's.
    Settings,
    ShowLog,
    HideLog,
    Undo,
    ViewBattlefield,
    /// The button that brings back a prompt hidden to show the battlefield.
    ViewBrowser,
}

/// Every control, in declaration order, so that `ALL[control as usize]` is `control`.
const ALL: [Control; 19] = [
    Control::Cancel,
    Control::Close,
    Control::Concede,
    Control::Console,
    Control::Done,
    Control::Leave,
    Control::Menu,
    Control::NewGame,
    Control::Phase,
    Control::PrivacyPolicy,
    Control::QuitGame,
    Control::ReportBug,
    Control::ReturnToGame,
    Control::Settings,
    Control::ShowLog,
    Control::HideLog,
    Control::Undo,
    Control::ViewBattlefield,
    Control::ViewBrowser,
];

/// Every control's English names, formatted once. The soft-lock probe asks whether a button
/// answers a decision on every frame of a game, and formatting the messages there allocated on
/// every frame, which the allocation tests of a held card and a still board forbid. So the
/// probe keeps one of these, made with the client.
#[derive(Debug)]
pub struct Names([Vec<String>; ALL.len()]);

impl Default for Names {
    fn default() -> Self {
        Self(ALL.map(|control| control.names(&english())))
    }
}

impl Names {
    /// Whether `name` is `control`'s name.
    #[must_use]
    pub fn is(&self, control: Control, name: &str) -> bool {
        self.0[control as usize].iter().any(|known| known == name)
    }

    /// Whether `name` is never pressed by the autoplayer (`NEVER_PRESSED`).
    #[must_use]
    pub fn never_pressed(&self, name: &str) -> bool {
        NEVER_PRESSED.iter().any(|&control| self.is(control, name))
    }
}

/// The buttons the autoplayer never presses and the soft-lock probe never counts as answering
/// a decision: those that end or leave the game, Report bug, and the privacy policy, which opens
/// the machine's browser.
pub const NEVER_PRESSED: [Control; 6] = [
    Control::Concede,
    Control::QuitGame,
    Control::NewGame,
    Control::Leave,
    Control::PrivacyPolicy,
    Control::ReportBug,
];

impl Control {
    /// The names the client draws this control with: one, or two for a control that two
    /// screens build from different messages.
    fn names(self, words: &Words) -> Vec<String> {
        let messages = match self {
            Self::Cancel => vec![Msg::prompt_cancel()],
            Self::Close => vec![Msg::screen_close()],
            Self::Concede => vec![Msg::screen_concede()],
            Self::Console => vec![Msg::screen_console_open()],
            Self::Done => vec![Msg::prompt_done()],
            Self::Leave => vec![Msg::hud_game_over_leave()],
            Self::Menu => vec![Msg::screen_menu()],
            Self::NewGame => vec![Msg::screen_new_game(), Msg::hud_game_over_new_game()],
            Self::Phase => return vec![phase::BUTTON.to_owned()],
            Self::PrivacyPolicy => vec![Msg::screen_privacy_policy()],
            Self::QuitGame => vec![Msg::screen_quit_game()],
            Self::ReportBug => vec![Msg::screen_report_bug()],
            Self::ReturnToGame => vec![Msg::screen_return_to_game()],
            Self::Settings => vec![Msg::screen_settings()],
            Self::ShowLog => return vec![log::SHOW.to_owned()],
            Self::HideLog => return vec![log::HIDE.to_owned()],
            Self::Undo => vec![Msg::screen_undo()],
            Self::ViewBattlefield => vec![Msg::hud_game_over_view_battlefield()],
            Self::ViewBrowser => vec![Msg::hud_remaining_view_browser()],
        };
        messages
            .iter()
            .map(|message| words.format(message))
            .collect()
    }

    /// Whether `name` is this control's name in English, the language every probe runs in.
    #[must_use]
    pub fn is(self, name: &str) -> bool {
        (self.names(&english()).iter()).any(|known| known == name)
    }

    /// Whether `locator` (`kit_probe::agent::tree::locator_of`) names a button that is this
    /// control.
    #[must_use]
    pub fn is_button(self, locator: &str) -> bool {
        locator
            .strip_prefix("button \"")
            .and_then(|rest| rest.rsplit_once("\" #"))
            .is_some_and(|(name, _)| self.is(&name.replace("\\\"", "\"").replace("\\\\", "\\")))
    }
}

/// Whether `name` is never pressed by the autoplayer (`NEVER_PRESSED`).
#[must_use]
pub fn never_pressed(name: &str) -> bool {
    NEVER_PRESSED.iter().any(|control| control.is(name))
}

/// Whether a button's name is the prompt bar's "Shortcut" button (`Msg::hud_shortcut`),
/// which opens the Propose Shortcut modal.
#[must_use]
pub fn is_shortcut(name: &str) -> bool {
    name == english().format(&Msg::hud_shortcut())
}

/// Whether a button's name is that of a keyboard cell in the Input section of Settings
/// (`Msg::screen_input_cell` with the Keyboard heading), whose press starts capturing a new key
/// for an action. The autoplayer never presses one: its random keys and its closing of a sheet
/// with Escape assume the default bindings. In one game of `legacy-lands` the random player
/// bound Cancel to another key, and the completer's Escape no longer closed the Quality Level
/// list that covered an open decision, so the run failed as a soft lock. The capture has its
/// own story (`settings-input-capture-desktop`).
#[must_use]
pub fn is_keyboard_binding(name: &str) -> bool {
    let words = english();
    let keyboard = words.format(&Msg::screen_input_keyboard());
    let suffix = words.format(&Msg::screen_input_cell("", keyboard.as_str()));
    name.len() > suffix.len() && name.ends_with(&suffix)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every control has a name, and no two controls share one, so a probe that skips one
    /// control never skips another by accident.
    #[test]
    fn each_control_has_its_own_names() {
        let words = english();
        let mut seen = Vec::new();
        for (index, control) in ALL.into_iter().enumerate() {
            assert_eq!(control as usize, index, "ALL is in declaration order");
            let names = control.names(&words);
            assert!(!names.is_empty(), "{control:?}");
            for name in names {
                assert!(!name.trim().is_empty(), "{control:?}");
                if let Some((other, _)) = seen.iter().find(|(c, n)| *c != control && *n == name) {
                    panic!("{control:?} and {other:?} are both named {name:?}");
                }
                seen.push((control, name));
            }
        }
    }

    /// A locator matches the control only with the button role and the whole name.
    #[test]
    fn a_locator_names_a_button_by_its_whole_name() {
        assert!(Control::Undo.is_button("button \"Undo\" #12"));
        assert!(!Control::Undo.is_button("button \"Undo all\" #12"));
        assert!(!Control::Undo.is_button("text \"Undo\" #12"));
        assert!(never_pressed("Quit Game") && never_pressed("Leave"));
        assert!(is_shortcut("Shortcut") && !is_shortcut("Shortcuts"));
        assert!(is_keyboard_binding("Cancel (Keyboard)"));
        assert!(!is_keyboard_binding("Cancel (Controller)") && !is_keyboard_binding("Keyboard"));
    }
}
