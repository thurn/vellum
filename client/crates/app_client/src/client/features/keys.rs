//! The keyboard shortcuts of the registered features (docs/vellum-3d-architecture.md, "Toolkit
//! capabilities"). Each feature declares its shortcuts as data on its registry entry, and this
//! router sends a key that no focused element took to the feature that declared it. `Client`
//! matches no chord of its own: the keys the bindings make navigation actions go to the
//! navigation stage first (`client/nav_input.rs`), the focused element's keys (Tab, Return, the
//! arrows and Escape) then belong to the flat layer, and every other key is one a feature
//! declared.

use app_screens::screens::bug_report::{self, BugStage};
use app_screens::screens::{Screen, Sheet, start};
use game_hud::prompts::bar;
use kit_scene::input::KeyResponse;
use kit_scene::rebinds::Rebinds;
use kit_scene::{Keys, Pressed, Reach, Shortcut};
use kit_ui::element::{Action, Chord};
use kit_ui::input::{Key, KeyPhase};
use vellum_messages::MessageId;

use super::{Client, REGISTRY, TestingScreen};

/// What a press of one of a feature's declared shortcuts sends: an action, the key taken with
/// nothing sent, or `None` where the shortcut does nothing now, which leaves the key to the
/// shortcuts after it.
pub(super) type OnKey = fn(&mut Client, Pressed) -> Option<KeyResponse<Action>>;

/// The response of a feature that declares no shortcut.
pub(super) fn none(_: &mut Client, _: Pressed) -> Option<KeyResponse<Action>> {
    None
}

/// The `console` row (Backquote, `` ` ``, `~`) opens the debug console on every screen.
pub(super) const CONSOLE_KEYS: [Shortcut; 1] =
    [Shortcut::action_said("console", MessageId::ScreenConsole).on_every_screen()];

pub(super) fn console(client: &mut Client, pressed: Pressed) -> Option<KeyResponse<Action>> {
    if !pressed.first || client.console_open() {
        return None;
    }
    Some(KeyResponse::Action(Action::new(
        crate::client::console::Message::Open,
    )))
}

/// The `bug_report` row (Cmd+B and Ctrl+B, and the Shift forms) opens the bug report on every
/// screen. The `save_report` row (Cmd+Return) saves the report.
pub(super) const BUG_REPORT_KEYS: [Shortcut; 2] = [
    Shortcut::action_said("bug_report", MessageId::ScreenReportBug).on_every_screen(),
    Shortcut::action_said("save_report", MessageId::ScreenShortcutSaveReport),
];

/// The `settings` row opens the game menu in a game, as the gear does, and the settings on every
/// other screen. It has no key until the player binds one, and Start on a controller
/// (`Client::pad_app_action`).
pub(super) const SETTINGS_KEYS: [Shortcut; 1] =
    [Shortcut::action_said("settings", MessageId::ScreenSettings).on_every_screen()];

pub(super) fn settings(client: &mut Client, pressed: Pressed) -> Option<KeyResponse<Action>> {
    if !pressed.first {
        return None;
    }
    client.settings_press().map(KeyResponse::Action)
}

impl Client {
    /// The press that opens the game menu in a game, or the settings elsewhere, unless the
    /// sheet it opens is already open.
    fn settings_press(&self) -> Option<Action> {
        if self.features.screen == Screen::Game {
            return (self.features.sheet != Some(Sheet::GameMenu))
                .then(|| Action::new(app_screens::screens::game_menu::Message::Open));
        }
        (self.features.sheet != Some(Sheet::Settings))
            .then(|| Action::new(app_screens::screens::settings::Message::Open))
    }

    pub(in crate::client) fn tool_press(&self, id: &str) -> Option<Action> {
        let has_recordings = !self
            .features
            .state_of::<TestingScreen>()
            .recordings
            .is_empty();
        start::tool_press(id, has_recordings)
    }

    /// What a controller button does that is an app action rather than navigation: Undo on the
    /// game screen, and opening the game menu or the settings. `None` for every other button.
    pub(in crate::client) fn pad_app_action(&self, button: &str) -> Option<Action> {
        let rebinds = self.rebinds();
        match rebinds.action_for_button(self.nav_context(), button)? {
            "undo" if self.features.screen == Screen::Game => Some(Action::new(bar::Message::Undo)),
            "settings" => self.settings_press(),
            _ => None,
        }
    }
}

/// The index in `BUG_REPORT_KEYS` of the key that saves the description.
const SAVE: usize = 1;

pub(super) fn bug_report(client: &mut Client, pressed: Pressed) -> Option<KeyResponse<Action>> {
    match pressed.index {
        0 if pressed.first => Some(KeyResponse::Action(Action::new(bug_report::Message::Open))),
        SAVE if client.bug_open()
            && matches!(client.features.bug().stage, BugStage::Describe { .. }) =>
        {
            Some(if pressed.first {
                KeyResponse::Action(Action::new(bug_report::Message::Save))
            } else {
                KeyResponse::Handled
            })
        }
        _ => None,
    }
}

/// The game's undo, and the keys that press the prompt's primary button: Space and
/// Return, as Space presses it in Arena whatever the prompt asks, whether that is to pass
/// priority, to submit a choice or to confirm a selection. The bindings give Space and Return
/// to the Primary and Confirm navigation actions first (`Client::nav_key`); these rows answer
/// when no binding does.
pub(super) const PROMPT_BAR: [Shortcut; 3] = [
    Shortcut::action_said("undo", MessageId::ScreenUndo).on_every_screen(),
    Shortcut::action_said("primary", MessageId::ScreenShortcutPressPrimary),
    Shortcut::action_said("confirm", MessageId::ScreenShortcutPressPrimary),
];

/// The index in `PROMPT_BAR` of the Confirm row, whose key is Return.
const RETURN: usize = 2;

pub(super) fn prompt_bar(client: &mut Client, pressed: Pressed) -> Option<KeyResponse<Action>> {
    if !pressed.first || client.features.screen != Screen::Game {
        return None;
    }
    if pressed.index == 0 {
        return Some(KeyResponse::Action(Action::new(bar::Message::Undo)));
    }
    // Return goes to the focused control before it reaches here, and a disabled one keeps it,
    // so that Return never passes priority behind a control the player chose. Space always
    // presses the primary button, focused control or not. A scrolling list that holds the
    // focus after a press on one of its entries is not a control (it has no press), so Return
    // still presses the primary button there.
    let prompts = &client.features.prompts;
    let quiet = client.features.sheet.is_none()
        && client.show.settled()
        && !prompts.waiting_for_reply()
        && prompts.current().is_some();
    if quiet && pressed.index == RETURN && client.layer.focused_control(client.features.layer_open)
    {
        return client
            .layer
            .focused_press(client.features.layer_open)
            .map(KeyResponse::Action);
    }
    client.primary_press().map(KeyResponse::Action)
}

impl Client {
    /// The press of the open prompt's primary button, when the game screen shows it
    /// enabled with no sheet over it and nothing in motion. Every prompt with an enabled primary
    /// button has one, not only priority: a choice's "Submit 1" is the same primary button as
    /// "Next" or "Resolve".
    pub(in crate::client) fn primary_press(&self) -> Option<Action> {
        let prompts = &self.features.prompts;
        if self.features.screen != Screen::Game
            || self.features.sheet.is_some()
            || !self.show.settled()
            || prompts.waiting_for_reply()
            || prompts.browser_hidden()
            // Space never passes priority behind the Propose Shortcut modal.
            || prompts.proposing().is_some()
        {
            return None;
        }
        let prompt = prompts.current()?;
        if let Some(button) = prompt.buttons.iter().find(|button| button.primary) {
            return button
                .enabled
                .then(|| Action::new(bar::Message::Button(button.id)));
        }
        prompts
            .default_candidate()
            .filter(|_| {
                prompt.body == vellum_protocol::prompt::ShapeBody::Candidates
                    && prompt.buttons.is_empty()
            })
            .map(|index| Action::new(game_hud::prompts::candidates::Message::Choose(index)))
    }
}

impl Client {
    /// What the number key `number` does while the open chooser holds its picks against a budget:
    /// it picks the mode in that place, as a press on its card would, or nothing where that mode
    /// cannot be picked. `None` for any other prompt, when the key goes to a group of targets.
    pub(in crate::client) fn pick_mode(&self, number: u8) -> Option<KeyResponse<Action>> {
        use vellum_protocol::prompt::{ButtonId, ShapeBody};

        let prompts = &self.features.prompts;
        if self.features.screen != Screen::Game
            || self.features.sheet.is_some()
            || prompts.browser_hidden()
        {
            return None;
        }
        let ShapeBody::Mode {
            selection: Some(selection),
            ..
        } = &prompts.current()?.body
        else {
            return None;
        };
        let left = selection.pawprints_left()?;
        let picked = (self.show.settled() && !prompts.waiting_for_reply())
            .then(|| {
                let place = usize::from(number).checked_sub(1)?;
                let option = selection.options.get(place)?;
                let index = option.candidate?;
                (option.pawprints.unwrap_or(0) <= left).then_some(ButtonId::Option { index })
            })
            .flatten();
        Some(picked.map_or(KeyResponse::Handled, |button| {
            KeyResponse::Action(Action::new(bar::Message::Button(button)))
        }))
    }
}

impl Client {
    /// Whether the screen `screen` is shown and takes keys: it is the current screen, and
    /// neither the settings, the game menu nor the bug report has taken its place, and the
    /// Analytics prompt is not waiting for an answer over it.
    pub(in crate::client) fn screen_shown(&self, screen: Screen) -> bool {
        self.features.screen == screen
            && !matches!(
                self.features.sheet,
                Some(Sheet::Settings | Sheet::Analytics | Sheet::GameMenu)
            )
            && !self.bug_froze_closed_screen()
    }

    /// Gives `key` to the declared shortcuts of `reach`, in the registry's order, and returns
    /// the response of the first one that `key` presses and that does something now.
    pub(in crate::client) fn declared_shortcut(
        &mut self,
        key: Key,
        reach: Reach,
    ) -> Option<KeyResponse<Action>> {
        REGISTRY.iter().find_map(|entry| {
            self.answer(key, entry.on_key, entry.shortcuts, |shortcut| {
                shortcut.reach == reach
            })
        })
    }

    /// Gives `key` to every declared shortcut of the feature `id`, as the open bug report
    /// takes its keys before anything else.
    pub(in crate::client) fn feature_shortcut(
        &mut self,
        id: &str,
        key: Key,
    ) -> Option<KeyResponse<Action>> {
        let entry = REGISTRY.iter().find(|entry| entry.id == id)?;
        self.answer(key, entry.on_key, entry.shortcuts, |_| true)
    }

    fn answer(
        &mut self,
        key: Key,
        on_key: OnKey,
        shortcuts: &[Shortcut],
        asked: impl Fn(&Shortcut) -> bool,
    ) -> Option<KeyResponse<Action>> {
        let (chord, mac) = (Chord::of(&key), self.mac());
        let first = key.phase == KeyPhase::Down;
        for (index, shortcut) in shortcuts.iter().enumerate() {
            let pressed = Pressed {
                index,
                chord,
                mac,
                first,
            };
            let hit = asked(shortcut) && presses(&self.rebinds(), shortcut.keys, pressed);
            if hit && let Some(response) = on_key(self, pressed) {
                return Some(response);
            }
        }
        None
    }

    /// Every keyboard shortcut a registered feature declares, in the registry's order, gathered
    /// once, as the settings sheet's Input section lists them and compares them on every frame.
    #[must_use]
    pub fn shortcuts() -> &'static [Shortcut] {
        static ALL: std::sync::LazyLock<Vec<Shortcut>> = std::sync::LazyLock::new(|| {
            (REGISTRY.iter())
                .flat_map(|entry| entry.shortcuts.iter().copied())
                .collect()
        });
        &ALL
    }
}

/// Whether the key of `pressed` presses `keys`: a binding's chord, or one of the keys of an
/// input row in the player's `rebinds`.
fn presses(rebinds: &Rebinds<'_>, keys: Keys, pressed: Pressed) -> bool {
    let chord = Some(pressed.chord);
    match keys {
        Keys::Binding(binding) => Chord::parse(binding, pressed.mac) == chord,
        Keys::Action(id) => rebinds
            .keys(id)
            .any(|key| Chord::parse(key, pressed.mac) == chord),
    }
}
