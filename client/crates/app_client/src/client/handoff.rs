//! The state one version of the library hands to the next when the app updates itself while
//! it runs. The host swaps the library, and the new version starts from nothing but its files
//! on disk, so without this a player on the start screen would see the deck, the AI effort and
//! the seed they had set go back to their defaults and keyboard focus move to the first
//! control.
//!
//! The handoff is a JSON object, which the host passes unchanged from the old library's
//! `vellum_client_handoff` to the new one's `VellumConfig`. The client core writes the screen,
//! the start screen's form and the name of the focused element. The host's feed adds what the
//! core does not hold, such as the music track and its position (`vellum_host::Feed::handoff`).
//! A reader ignores fields it does not know and keeps its defaults for fields that are missing
//! or of the wrong type, so that any two versions can hand off to each other.

use app_screens::screens::{Screen, start};
use kit_frame::frame::ElementId;
use serde_json::{Map, Value, json};

use super::Client;

/// The name a handoff's form gives `format`.
fn format_name(format: start::FormatPick) -> &'static str {
    match format {
        start::FormatPick::Dandan => "dandan",
        start::FormatPick::Constructed => "constructed",
        start::FormatPick::Commander => "commander",
    }
}

/// The screens a handoff can reopen. The game comes back from the session, which resumes it.
const REOPENED: [Screen; 3] = [Screen::Start, Screen::Gallery, Screen::Testing];

impl Client {
    /// What this client hands to the next version of the library: the screen, the start
    /// screen's new-game form and the name of the focused element.
    #[must_use]
    pub fn handoff(&self) -> Value {
        let form = self.features.start_form();
        let mut handoff = Map::new();
        handoff.insert("screen".to_owned(), json!(self.features.screen.name()));
        let mut saved_form = json!({
            "deck": form.deck,
            "opponentDeck": form.opponent_deck,
            "commander": form.commander,
            "format": format_name(form.format),
            // A version from before Dandân was a format of its own reads only this.
            "commanderGame": form.format == start::FormatPick::Commander,
            "opponents": form.opponents,
            "effort": form.effort,
            "fair": form.fair,
            "seed": form.seed,
        });
        if !form.match_options.is_default() {
            saved_form["matchOptions"] = json!(form.match_options);
        }
        if !form.host_options.is_default() {
            saved_form["hostOptions"] = json!(form.host_options);
        }
        handoff.insert("start".to_owned(), saved_form);
        if let Some(name) = self.focused_name() {
            handoff.insert("focus".to_owned(), json!(name));
        }
        if let Some(menu) = self.menu_handoff() {
            handoff.insert("menu".to_owned(), menu);
        }
        Value::Object(handoff)
    }

    /// Takes over the state the previous version of the library handed over (`handoff`), before
    /// the first frame. Fields it does not know are ignored, and a missing field leaves what it
    /// would set at its default.
    pub fn apply_handoff(&mut self, handoff: &Value) {
        let Some(handoff) = handoff.as_object() else {
            return;
        };
        // A late library handoff cannot displace an actual game.
        if self.features.resuming()
            || self.game_in_progress()
            || (self.screen() == Screen::Game && self.views != 0)
        {
            return;
        }
        let defaults = self.features.start_form();
        if self.views == 0
            && self.screen() == Screen::Game
            && (handoff.contains_key("start") || handoff.contains_key("menu"))
        {
            self.open_destination(Screen::Start);
        }
        if let Some(form) = handoff.get("start").filter(|form| form.is_object()) {
            self.restore_form(form);
        }
        let screen = (handoff.get("screen").and_then(Value::as_str))
            .and_then(|name| REOPENED.into_iter().find(|screen| screen.name() == name));
        if let Some(screen) = screen
            && screen != self.features.screen
        {
            self.update_start(&start::Message::Open(screen));
        }
        self.features.handoff_focus = (handoff.get("focus").and_then(Value::as_str))
            .filter(|name| !name.is_empty())
            .map(str::to_owned);
        let configured = self.features.start_form() != defaults
            || self.features.handoff_focus.as_deref() == Some(start::SEED);
        self.restore_menu(handoff, configured);
        self.show_screen();
    }

    /// Sets the new-game form from a handoff's `start` object, keeping the current value of
    /// each control it does not give.
    fn restore_form(&mut self, given: &Value) {
        let mut form = self.features.start_form();
        if let Some(deck) = given.get("deck").and_then(Value::as_str) {
            deck.clone_into(&mut form.deck);
        }
        if let Some(deck) = given.get("opponentDeck").and_then(Value::as_str) {
            deck.clone_into(&mut form.opponent_deck);
        }
        if let Some(deck) = given.get("commander").and_then(Value::as_str) {
            deck.clone_into(&mut form.commander);
        }
        let named = (given.get("format").and_then(Value::as_str)).and_then(|name| {
            start::FormatPick::ALL
                .into_iter()
                .find(|format| format_name(*format) == name)
        });
        if let Some(format) = named {
            form.format = format;
        } else if let Some(commander) = given.get("commanderGame").and_then(Value::as_bool) {
            form.format = if commander {
                start::FormatPick::Commander
            } else {
                start::FormatPick::Constructed
            };
        }
        if let Some(opponents) = given.get("opponents").and_then(Value::as_u64) {
            form.opponents = u8::try_from(opponents).unwrap_or(u8::MAX);
        }
        if let Some(effort) = given.get("effort").and_then(Value::as_u64) {
            form.effort = u8::try_from(effort).unwrap_or(u8::MAX);
        }
        if let Some(fair) = given.get("fair").and_then(Value::as_bool) {
            form.fair = fair;
        }
        if let Some(options) = given
            .get("matchOptions")
            .and_then(|value| serde_json::from_value(value.clone()).ok())
        {
            form.match_options = options;
        }
        if let Some(options) = given
            .get("hostOptions")
            .and_then(|value| serde_json::from_value(value.clone()).ok())
        {
            form.host_options = options;
        }
        if let Some(seed) = given.get("seed").and_then(Value::as_str) {
            seed.clone_into(&mut form.seed);
        }
        self.update_start(&start::Message::Restore(form));
    }

    /// The element keyboard focus is on, if any: a focus target, or else the flat layer's
    /// focused element.
    pub(crate) fn focused_id(&self) -> Option<ElementId> {
        self.focus()
            .map(|focus| focus.id)
            .or_else(|| self.layer.focused())
    }

    /// The name of the flat-layer element keyboard focus is on, if any.
    pub(crate) fn focused_name(&self) -> Option<&str> {
        self.layer
            .name_of(self.focused_id()?)
            .filter(|name| !name.is_empty())
    }

    /// Gives the focus to a field waiting for the screen to show it (`focus_after_show`), or to
    /// the element a handoff named. Called each time the screen is shown. The handed-off name is
    /// forgotten once a screen has been shown, so that focus never jumps there later.
    pub(super) fn focus_waiting(&mut self) {
        if let Some(field) = self.features.focus_after_show.take() {
            self.layer.focus_field(field);
        }
        if !self.layer.showing() {
            return;
        }
        let Some(name) = self.features.handoff_focus.take() else {
            return;
        };
        if let Some(id) = self.layer.screen_element(&name) {
            self.layer.focus(Some(id));
        }
    }
}
