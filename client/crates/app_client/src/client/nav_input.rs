//! Navigation actions: what a key or a controller button means once the player's bindings
//! (`kit_scene::rebinds::Rebinds`, over the defaults of `data/client/input.json`) have mapped
//! it, or what a host or test hands over directly (`Input::Nav`). The key router gives a key to
//! this stage after the open overlays and the edited text field and before the flat layer's
//! focused control (`Client::focused_key`).
//!
//! What wins when two things want the same key:
//!
//! - A focused control with its own use for a move key keeps it: a list or menu moves its
//!   highlight, a slider takes left and right, and the scroll area that holds the focus
//!   scrolls (`Client::control_key`). Once it is at its end that way, the move goes on to the
//!   nearest target (`focus_search::nearest`). With nothing focused, the first move focuses the
//!   first pressable hand card, else the primary button.
//! - Confirm (Return) presses the focused table object as a click on it does
//!   (`Client::confirm`) while the focus highlight shows. A focused flat control, or nothing
//!   shown focused, leaves Return to its meaning before navigation: the focused control's
//!   press, else the primary button (`features::keys::PROMPT_BAR`). On a card that a split
//!   prompt lets the player carry between its piles, Confirm picks the card up instead; while
//!   it is held, the moves go among the places it can be dropped and Confirm drops it
//!   (`crate::client::pickup`). A card of an order tray and an item of an order prompt's row
//!   are picked up the same way, and left and right move them one place along the row
//!   (`crate::client::item_pickup`).
//! - Primary (Space) always presses the primary button, whatever is focused.
//! - Cancel (Escape) closes what is open, in this order: an object picked up by a press goes
//!   back, the search text of a card catalog is cleared, the text field being edited (which
//!   takes every other key) is left, the bug report closes, the enlarged card closes, the open sheet or menu closes, the decline button of the prompt a card opened is
//!   pressed, and then the focus highlight hides. When none of those applies, Escape goes on to
//!   what it did before.
//! - Next and previous group (Tab and Shift+Tab) and the numbered groups walk the groups of
//!   targets on the game screen when no sheet or menu is open. Inside a
//!   sheet or menu, on every other screen, and where all the targets are in one group, Tab
//!   walks the controls in tree order as before.
//!
//! - Scroll up and down (Page Up and Page Down) scroll the scroll area that holds the focus a
//!   page, or the one under the pointer while no focus is shown; the controller's right stick
//!   scrolls the same area (`crate::client::scrolling`). Moving the focus to a target near the
//!   edge of its scroll area scrolls the area so that the target and the next one are in view.
//!
//! - The held action, full control while its key (Control) or button (the right trigger) is
//!   down, is seen before every other step, open overlays and the edited text field included,
//!   so that its up always ends the hold (`crate::client::hold`).
//!
//! An action that applies to nothing here leaves its key to the steps after this one.

use app_screens::screens::Screen;
use game_hud::hud::inspector::Message as InspectorMessage;
use game_hud::prompts::catalog;
use kit_frame::frame::{Place, Wake};
use kit_scene::focus_search::{self, Direction};
use kit_scene::input::KeyResponse;
use kit_scene::rebinds::Rebinds;
use kit_scene::targets::Scope;
use kit_ui::element::Action;
use kit_ui::input::{
    Input as DeviceInput, Key, KeyCode, KeyPhase, Modifiers, Nav, NavEvent, NavPhase, PadDirection,
    PadEvent,
};
use vellum_protocol::prompt::{ButtonId, Click, Purpose, ShapeBody};

use super::Client;

impl Client {
    /// Takes a navigation action or a controller event from the host and acts on it. An action
    /// that applies to nothing on the navigation stage gets the meaning its usual key would
    /// have: Confirm presses the focused control or the primary button, and the group actions
    /// walk the open sheet's controls.
    pub(super) fn nav_input(&mut self, event: DeviceInput) {
        if self.menu_location().is_some() {
            self.menu_nav(&event);
            self.features.navigation.carried = Some(event);
            return;
        }
        if let DeviceInput::Pad(pad) = event
            && self.hold_pad(pad)
        {
            self.features.navigation.carried = Some(event);
            return;
        }
        if self.capture_nav(&event) {
            self.features.navigation.carried = Some(event);
            return;
        }
        if let DeviceInput::Pad(PadEvent::Down(button)) = event
            && let Some(action) = self.pad_app_action(button.name())
        {
            self.features.navigation.carried = Some(event);
            self.dispatch(&action);
            return;
        }
        if self.throw_event(&event) {
            self.features.navigation.carried = Some(event);
            return;
        }
        let nav = match event {
            DeviceInput::Nav(NavEvent { action, phase }) => {
                (phase != NavPhase::Up).then_some(action)
            }
            DeviceInput::Pad(PadEvent::Scroll(points)) => {
                self.scroll_stick(points);
                None
            }
            DeviceInput::Pad(pad) => self.pad_action(pad),
            _ => None,
        };
        self.features.navigation.carried = Some(event);
        if let Some(nav) = nav
            && let Some(KeyResponse::Action(action)) =
                self.nav_action(nav).or_else(|| self.nav_fallback(nav))
        {
            self.dispatch(&action);
        }
    }

    /// The last navigation action or controller event the client was handed, if any.
    #[must_use]
    pub fn last_nav_input(&self) -> Option<&DeviceInput> {
        self.features.navigation.carried.as_ref()
    }

    /// The navigation stage of the key router: the action the bindings give `key` in the
    /// current context, acted on. `None` leaves the key to the flat layer and the shortcuts.
    pub(super) fn nav_key(&mut self, key: Key) -> Option<KeyResponse<Action>> {
        if key.phase == KeyPhase::Up {
            return None;
        }
        let first = key.phase == KeyPhase::Down;
        let nav = {
            let rebinds = self.rebinds();
            nav_of(rebinds.action_for_key(self.nav_context(), &key, self.mac())?)?
        };
        // Only a move repeats while its key is held.
        if !first && !is_move(nav) {
            return None;
        }
        self.nav_action(nav)
    }

    /// The player's bindings over the defaults of the input table.
    pub(super) fn rebinds(&self) -> Rebinds<'_> {
        Rebinds::borrow(&self.data().input.actions, &self.settings.input)
    }

    /// The context whose bindings apply now (`kit_base::data::input::CONTEXTS`).
    #[must_use]
    pub fn nav_context(&self) -> &'static str {
        let open = self.features.layer_open;
        if self.features.sheet.is_some() || Scope::of(&self.layer, open) != Scope::Screen {
            return "sheet";
        }
        match self.features.screen {
            _ if self.menu_page().is_some() => kit_scene::rebinds::GLOBAL,
            Screen::Start | Screen::Gallery => "start",
            Screen::Testing => "testing",
            Screen::Game if self.features.dock_over(self.session) => "testing",
            Screen::Game => "game",
        }
    }

    /// The navigation action a controller event gives: a direction moves, and a button gives
    /// the action the bindings put on it.
    pub(super) fn pad_action(&self, pad: PadEvent) -> Option<Nav> {
        match pad {
            PadEvent::Down(button) => {
                let rebinds = self.rebinds();
                nav_of(rebinds.action_for_button(self.nav_context(), button.name())?)
            }
            PadEvent::Move(moved) => {
                (moved.phase != NavPhase::Up).then_some(match moved.direction {
                    PadDirection::Up => Nav::Up,
                    PadDirection::Down => Nav::Down,
                    PadDirection::Left => Nav::Left,
                    PadDirection::Right => Nav::Right,
                })
            }
            PadEvent::Up(_)
            | PadEvent::Scroll(_)
            | PadEvent::Connected
            | PadEvent::Disconnected => None,
        }
    }

    /// Acts on `nav` as the navigation stage does, or returns `None` where it applies to
    /// nothing.
    fn nav_action(&mut self, nav: Nav) -> Option<KeyResponse<Action>> {
        let handled = |done: bool| done.then_some(KeyResponse::Handled);
        match nav {
            Nav::Up | Nav::Down | Nav::Left | Nav::Right => {
                let (code, direction) = match nav {
                    Nav::Up => (KeyCode::ArrowUp, Direction::Up),
                    Nav::Down => (KeyCode::ArrowDown, Direction::Down),
                    Nav::Left => (KeyCode::ArrowLeft, Direction::Left),
                    _ => (KeyCode::ArrowRight, Direction::Right),
                };
                let arrow = Key {
                    code,
                    phase: KeyPhase::Down,
                    modifiers: Modifiers::default(),
                };
                if self.move_held(direction) {
                    return Some(KeyResponse::Handled);
                }
                if let Some(response) = self.control_key(arrow) {
                    return Some(response);
                }
                self.routes.row_focus = None;
                handled(self.focus_by(true, |targets, from| {
                    focus_search::nearest(targets, from, direction)
                }))
            }
            Nav::NextGroup | Nav::PreviousGroup => {
                let forward = nav == Nav::NextGroup;
                let walks = self.walks_groups();
                if walks && self.step_damage_source(forward) {
                    return Some(KeyResponse::Handled);
                }
                // With one group of targets, as while table objects are not listed, Tab walks
                // that group's controls in tree order instead.
                handled(
                    walks
                        && self.focus_by(false, |targets, from| {
                            let first = targets.first().map(|target| target.group);
                            (targets.iter().any(|target| Some(target.group) != first))
                                .then(|| focus_search::next_group(targets, from, forward))
                                .flatten()
                        }),
                )
            }
            Nav::Group(number) => {
                if let Some(response) = self.pick_mode(number) {
                    return Some(response);
                }
                let walks = self.walks_groups();
                handled(
                    walks
                        && self.focus_by(false, |targets, from| {
                            focus_search::jump_group(targets, from, number)
                        }),
                )
            }
            Nav::Confirm => {
                if self.put_down() {
                    return Some(KeyResponse::Handled);
                }
                let focus = self.focus().filter(|_| self.focus_shown())?;
                if focus.place == Place::Layer {
                    if self.pick_up_item(focus.id) {
                        return Some(KeyResponse::Handled);
                    }
                    // A control that the layer's own focus does not hold, such as a life
                    // total a prompt lets the player pick (a float over the table), has no
                    // press for `nav_fallback` to find, so Confirm presses it where the
                    // pointer would.
                    let open = self.features.layer_open;
                    let pressable = (self.last_frame().resolved.iter())
                        .any(|element| element.id == focus.id && element.interactive);
                    if self.layer.focused_press(open).is_some() || !pressable {
                        return None;
                    }
                    self.confirm();
                    return Some(KeyResponse::Handled);
                }
                if !self.pick_up(focus.press) {
                    self.confirm();
                }
                Some(KeyResponse::Handled)
            }
            Nav::Primary => self.primary_press().map(KeyResponse::Action),
            Nav::Inspect => {
                if !self.focus_shown() || self.focus().is_none() {
                    return None;
                }
                self.inspect_focused();
                Some(KeyResponse::Handled)
            }
            Nav::Cancel => self.cancel(),
            Nav::ScrollUp | Nav::ScrollDown => handled(self.scroll_page(nav == Nav::ScrollDown)),
        }
    }

    /// What a controller action that the navigation stage left does, as its usual key would.
    fn nav_fallback(&mut self, nav: Nav) -> Option<KeyResponse<Action>> {
        let open = self.features.layer_open;
        match nav {
            Nav::Confirm => (self.layer.focused_press(open))
                .or_else(|| self.primary_press())
                .map(KeyResponse::Action),
            Nav::NextGroup | Nav::PreviousGroup => {
                self.routes.row_focus = None;
                self.layer.move_focus(nav == Nav::NextGroup, open);
                self.reveal_layer_focus();
                Some(KeyResponse::Handled)
            }
            _ => None,
        }
    }

    /// Whether the group actions walk the groups of targets: on the game screen, with no sheet or
    /// menu open.
    fn walks_groups(&self) -> bool {
        self.screen_shown(Screen::Game)
            && self.features.sheet.is_none()
            && Scope::of(&self.layer, self.features.layer_open) == Scope::Screen
    }

    /// Cancel: closes the first open thing of the order in the module's documentation, or
    /// hides the focus highlight; `None` when there is nothing to close or hide. A sheet or
    /// menu is closed here only when one is open, so that on a screen without one Escape
    /// keeps its own meaning, such as Back.
    pub(super) fn cancel(&mut self) -> Option<KeyResponse<Action>> {
        if self.put_back() {
            return Some(KeyResponse::Handled);
        }
        // Back clears a catalog search before leaving the field. The choice is still open.
        if self.screen_shown(Screen::Game)
            && self.features.sheet.is_none()
            && self.features.inspector().pinned_slot().is_none()
            && self
                .features
                .prompts
                .answerable_prompt()
                .is_some_and(catalog::is_searchable)
            && !self.field(catalog::FIELD).text.is_empty()
        {
            self.layer.focus_field(catalog::FIELD);
            self.edit(kit_ui::layout::Edit::Replace(""));
            return Some(KeyResponse::Handled);
        }
        // The text field being edited takes every key but this one, which leaves it.
        if let Some(id) = self.layer.edited_id() {
            let automatic = self.features.sheet.is_none()
                && self.features.tool().is_some()
                && self
                    .features
                    .menu
                    .as_mut()
                    .and_then(|menu| menu.editing_tool.take())
                    != Some(id);
            if !automatic {
                self.layer.focus(None);
                return Some(KeyResponse::Handled);
            }
        }
        // The bug report is a sheet of its own, which Escape closes (`Client::bug_key`).
        if self.bug_open() {
            self.set_sheet(None);
            return Some(KeyResponse::Handled);
        }
        // The game menu puts its question away first, then closes.
        if self.features.sheet == Some(app_screens::screens::Sheet::GameMenu) {
            return Some(KeyResponse::Action(Action::new(
                app_screens::screens::game_menu::Message::Cancel,
            )));
        }
        if self.features.inspector().pinned_slot().is_some()
            || self.routes.held_protection.is_some()
        {
            self.features.inspect(&InspectorMessage::Pin(None));
            self.routes.held_protection = None;
            self.wake = Wake::Now;
            return Some(KeyResponse::Handled);
        }
        let open = self.features.layer_open;
        if (self.features.sheet.is_some() || Scope::of(&self.layer, open) != Scope::Screen)
            && let Some(action) = self.layer.close_press(open)
        {
            return Some(KeyResponse::Action(action));
        }
        if self.menu_location().is_some() {
            use app_screens::screens::start::{Message, menu::MenuAction};
            if self.features.sheet.is_some() || self.features.start_dealing() {
                return Some(KeyResponse::Handled);
            }
            return Some(KeyResponse::Action(Action::new(Message::Menu(
                MenuAction::Back,
            ))));
        }
        if let Some(click) = self.prompt_cancel_click() {
            self.click(click);
            return Some(KeyResponse::Handled);
        }
        // Nothing is left to close: on the game screen Escape opens the game menu, as Arena's
        // does, unless the decision has an enabled Cancel button that takes an answer back.
        if self.screen_shown(Screen::Game)
            && self.features.sheet.is_none()
            && Scope::of(&self.layer, open) == Scope::Screen
            && !self.decision_cancellable()
        {
            self.set_sheet(Some(app_screens::screens::Sheet::GameMenu));
            return Some(KeyResponse::Handled);
        }
        if self.focus_shown() {
            self.hide_focus();
            return Some(KeyResponse::Handled);
        }
        None
    }

    /// Whether the open decision has an enabled Cancel button, which Escape presses as it
    /// always has instead of opening the game menu.
    fn decision_cancellable(&self) -> bool {
        (self.features.prompts.answerable_prompt()).is_some_and(|prompt| {
            prompt
                .buttons
                .iter()
                .any(|button| button.id == ButtonId::Cancel && button.enabled)
        })
    }

    /// Back edits the open prompt without taking back an earlier decision. During a counter
    /// payment it restores Pay 0. Only pressing Pay commits the choice, even at zero.
    fn prompt_cancel_click(&self) -> Option<Click> {
        let prompt = self.features.prompts.answerable_prompt()?;
        if prompt.is(Purpose::PayAnyCounters)
            && matches!(prompt.body, ShapeBody::Number { value: 1.., .. })
        {
            return Some(Click::Number { n: 0, on: None });
        }
        // Other prompts word their decline as something else, such as the mulligan's.
        if !prompt.is(Purpose::Act) {
            return None;
        }
        (prompt.buttons.iter())
            .find(|button| {
                button.enabled
                    && button.id == ButtonId::Decline
                    && button.label == prompt.words.cancel
            })
            .map(|button| Click::Button { button: button.id })
    }
}

/// The navigation action an input table action id names, if it names one.
pub(super) fn nav_of(id: &str) -> Option<Nav> {
    Some(match id {
        "move_up" => Nav::Up,
        "move_down" => Nav::Down,
        "move_left" => Nav::Left,
        "move_right" => Nav::Right,
        "confirm" => Nav::Confirm,
        "cancel" => Nav::Cancel,
        "inspect" => Nav::Inspect,
        "primary" => Nav::Primary,
        "next_group" => Nav::NextGroup,
        "previous_group" => Nav::PreviousGroup,
        "scroll_up" => Nav::ScrollUp,
        "scroll_down" => Nav::ScrollDown,
        _ => return id.strip_prefix("group_")?.parse().ok().map(Nav::Group),
    })
}

const fn is_move(nav: Nav) -> bool {
    matches!(nav, Nav::Up | Nav::Down | Nav::Left | Nav::Right)
}
