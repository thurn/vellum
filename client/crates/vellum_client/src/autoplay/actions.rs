//! What the autoplayer does in one tick: the actions, the seeded choice among them, and how each
//! is delivered to the client as device input.

use std::fmt;

use app_client::{Client, Input};
use glam::Vec2;
use kit_frame::frame::Role;
use kit_ui::input::{
    Button, Input as DeviceInput, Key, KeyCode, KeyPhase, Modifiers, Nav, NavEvent, NavPhase,
    PadButton, PadDirection, PadEvent, PadMove, PadStick, Pointer, PointerKind, PointerPhase,
};

use game_probe::agent::controls::Control;
use vellum_protocol::protocol::PlayerView;

use super::{Target, nav, pad};

/// An action the autoplayer takes in one tick.
#[derive(Clone, Debug, PartialEq)]
pub(super) enum Action {
    /// Nothing: the clock moves on.
    Wait,
    Press(Target),
    /// The same press delivered twice in one tick, as an impatient double click.
    PressTwice(Target),
    Drag(Target, Target),
    Key(KeyCode),
    /// A navigation event, with no pointer.
    Nav(Nav),
    /// A controller button pressed and let go.
    PadPress(PadButton),
    /// A d-pad or left-stick direction pushed and let go.
    PadMove(PadStick, PadDirection),
    /// Any other controller event: connecting, disconnecting, the right stick.
    Pad(PadEvent),
    /// The controller disconnects while a card is picked up, or while none is.
    Disconnect {
        held: bool,
    },
    /// The controller connects again, with the card picked up before it went still held, or
    /// with none.
    Reconnect {
        held: bool,
    },
    /// A press on the settings button; Escape closes the sheet `SETTINGS_OPEN` ticks later.
    Settings(Target),
}

impl fmt::Display for Action {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Wait => write!(f, "wait"),
            Self::Press(target) => write!(f, "press {}", target.locator),
            Self::PressTwice(target) => write!(f, "press twice {}", target.locator),
            Self::Drag(from, to) => write!(f, "drag {} to {}", from.locator, to.locator),
            Self::Key(code) => write!(f, "key {code:?}"),
            Self::Nav(nav) => write!(f, "nav {nav:?}"),
            Self::PadPress(button) => write!(f, "pad press {}", button.name()),
            Self::PadMove(stick, direction) => write!(f, "pad move {stick:?} {direction:?}"),
            Self::Pad(event) => write!(f, "pad {event:?}"),
            Self::Disconnect { held: true } => write!(f, "pad Disconnected with a card held"),
            Self::Disconnect { held: false } => write!(f, "pad Disconnected"),
            Self::Reconnect { held: true } => write!(f, "pad Connected with a card held"),
            Self::Reconnect { held: false } => write!(f, "pad Connected"),
            Self::Settings(target) => write!(f, "settings {}", target.locator),
        }
    }
}

/// A seeded generator of the `SplitMix64` kind: enough for choosing actions, and no dependency.
pub(super) struct Rng(pub(super) u64);

impl Rng {
    pub(super) fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A number below `bound`, which is above 0.
    pub(super) fn below(&mut self, bound: usize) -> usize {
        usize::try_from(self.next() % bound as u64).expect("below a usize")
    }

    pub(super) fn pick<'a, T>(&mut self, items: &'a [T]) -> Option<&'a T> {
        (!items.is_empty()).then(|| &items[self.below(items.len())])
    }
}

/// How many ticks one turn may last before random play hurries it along (`actions::choose`).
/// Random play that casts a creature for free over and over, as Aluren allows, returns it to
/// hand with a mandatory trigger and recasts it each time it happens to press that card, so a
/// game of `legacy-omni-aluren` stayed in one turn for the rest of `MOST_TICKS`. The ticks of
/// a turn that ends are far fewer.
const TURN_PATIENCE: u32 = 1500;

/// The turn the game is in and the tick it began at, for `TURN_PATIENCE`.
#[derive(Default)]
pub(super) struct Patience {
    turn: Option<u16>,
    began: u32,
}

impl Patience {
    /// Whether the turn `view` shows has lasted `TURN_PATIENCE` ticks at `tick`.
    pub(super) fn ran_out(&mut self, view: Option<&PlayerView>, tick: u32) -> bool {
        let turn = view.map(|view| view.turn.number);
        if self.turn != turn {
            (self.turn, self.began) = (turn, tick);
        }
        tick - self.began >= TURN_PATIENCE
    }
}

/// How many ticks the settings sheet stays open before the autoplayer presses Escape.
const SETTINGS_OPEN: u32 = 30;

/// How many ticks after pressing Undo before the autoplayer may press Undo again: ten seconds
/// of the client's clock, so Undo is exercised without letting repeated undos during
/// animations walk a run backwards until `MOST_TICKS`.
const UNDO_COOLDOWN: u32 = 600;

/// How far the settings action has gone through the game menu, which stands between the Menu
/// button and the settings sheet in a game.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ThroughMenu {
    /// The settings action did not open the game menu.
    No,
    /// The settings action pressed Menu, and the game menu's Settings is pressed next.
    Opened,
    /// The game menu's Settings was pressed, so closing the sheet leaves the game menu open.
    Inside,
}

/// Picks the next action for `tick` and updates the settings-close and undo cooldowns.
#[expect(clippy::too_many_arguments, reason = "local loop state of `ticks`")]
pub(super) fn next_action(
    padding: bool,
    navigating: bool,
    tick: u32,
    client: &Client,
    targets: &[Target],
    pad: &mut pad::Pad,
    navigator: &mut nav::Navigator,
    rng: &mut Rng,
    hurry: bool,
    close_settings: &mut Option<u32>,
    through_menu: &mut ThroughMenu,
    undo_after: &mut u32,
) -> Action {
    let action = if padding {
        pad.next(client)
    } else if navigating {
        Action::Nav(navigator.next(client))
    } else if *close_settings == Some(tick) {
        // Escape closes the settings sheet back to the game menu, and a second Escape on the
        // next tick closes the game menu.
        *close_settings = (*through_menu == ThroughMenu::Inside).then_some(tick + 1);
        *through_menu = ThroughMenu::No;
        Action::Key(KeyCode::Escape)
    } else if *through_menu == ThroughMenu::Opened
        && let Some(settings) = targets.iter().find(|t| is_game_menu_settings(&t.locator))
    {
        // In a game the Menu button opens the game menu, and its Settings opens the sheet that
        // the settings action explores.
        *through_menu = ThroughMenu::Inside;
        Action::Press(settings.clone())
    } else if *through_menu == ThroughMenu::Inside && targets.is_empty() {
        // The sheet takes no press while it replaces the game menu, and Escape then would
        // close it at once.
        Action::Wait
    } else {
        choose(rng, targets, hurry)
    };
    if let Action::Settings(target) = &action {
        *close_settings = Some(tick + SETTINGS_OPEN);
        *through_menu = if Control::Menu.is_button(&target.locator) {
            ThroughMenu::Opened
        } else {
            ThroughMenu::No
        };
    }
    if action.presses_undo() {
        *undo_after = tick + UNDO_COOLDOWN;
    }
    action
}

/// One action from the seed. The primary button, when there is one, is pressed often enough
/// that games end; the rest share what is left. When `hurry` is set, because the turn has gone
/// on for `TURN_PATIENCE` ticks, the primary button, when there is one, takes nine in ten of the
/// choices instead.
pub(super) fn choose(rng: &mut Rng, targets: &[Target], hurry: bool) -> Action {
    let primary: Vec<Target> = targets.iter().filter(|t| t.primary).cloned().collect();
    let cards: Vec<Target> = targets
        .iter()
        .filter(|t| t.role == Role::Card)
        .cloned()
        .collect();
    let settings: Vec<Target> = targets
        .iter()
        .filter(|t| t.role == Role::Button && is_settings(&t.locator))
        .cloned()
        .collect();
    // An information card pinned open takes every press but its own, which the autoplayer
    // never makes, so with nothing pressable Escape closes it.
    if targets.is_empty() {
        return Action::Key(KeyCode::Escape);
    }
    // The phase stops panel, opened by the Phase button, covers the hand and the prompt's
    // buttons and offers only its toggles, which answer no decision. A player closes it with
    // the Phase button again, so the policy does too, rather than wait for chance to press it.
    if !targets.iter().any(|t| t.primary || t.role == Role::Card)
        && targets.iter().any(|t| t.role == Role::Toggle)
        && let Some(phase) = targets
            .iter()
            .find(|t| Control::Phase.is_button(&t.locator))
    {
        return Action::Press(phase.clone());
    }
    let roll = rng.below(100);
    if hurry && roll < 90 {
        // The settings sheet's tabs and choices are highlighted when chosen, and none of them closes
        // the sheet. A turn that began hurrying with the sheet open pressed them for the rest
        // of the run, so a hurried turn closes the sheet first.
        if let Some(close) = targets.iter().find(|t| is_sheet_close(&t.locator)) {
            return Action::Press(close.clone());
        }
        // With no primary button on screen, as when the game log covers the prompt, the
        // usual choice below goes on. Waiting instead left only the rolls of 90 and up, whose
        // one press is a double press, so in one game the log's Hide log button closed and
        // reopened the log for the rest of the run.
        if let Some(primary) = rng.pick(&primary) {
            return Action::Press(primary.clone());
        }
    }
    let chosen = match roll {
        0..40 => rng.pick(&primary).cloned().map(Action::Press),
        40..72 => rng.pick(targets).cloned().map(Action::Press),
        72..80 => rng
            .pick(&cards)
            .cloned()
            .zip(rng.pick(targets).cloned())
            .map(|(from, to)| Action::Drag(from, to)),
        80..88 => {
            let keys = [
                KeyCode::Space,
                KeyCode::Enter,
                KeyCode::Escape,
                KeyCode::Tab,
            ];
            Some(Action::Key(keys[rng.below(keys.len())]))
        }
        88..92 => rng.pick(targets).cloned().map(Action::PressTwice),
        92..94 => rng.pick(&settings).cloned().map(Action::Settings),
        _ => None,
    };
    chosen.unwrap_or(Action::Wait)
}

/// Whether a button's locator names the button that opens the settings sheet or the game menu:
/// the game menu's Settings, and the Menu button that opens the game menu in a game.
pub(super) fn is_settings(locator: &str) -> bool {
    Control::Settings.is_button(locator) || Control::Menu.is_button(locator)
}

/// Whether a button's locator names the game menu's Settings, which opens the settings sheet.
fn is_game_menu_settings(locator: &str) -> bool {
    Control::Settings.is_button(locator)
}

/// Whether a button's locator names the button that closes the settings sheet.
fn is_sheet_close(locator: &str) -> bool {
    Control::Close.is_button(locator)
}

/// Whether an element's name is that of an information card, the note that a setting's (i)
/// button pins open. A press on it closes it, and the press that follows lands on the sheet
/// control under it, such as Concede, which the autoplayer never presses by name. The (i)
/// button that opened the card toggles it just the same.
pub(super) fn is_info_card(name: &str) -> bool {
    kit_ui::widgets::amethyst::preferences::is_info_card(name)
}

/// Whether a button's name is the "Shortcut" button. Random play never presses it: its
/// modal asks the engine to repeat a loop, and a player who proposes one at
/// random keeps the loop going for the whole run. In a game of `legacy-omni-aluren` that
/// recast Acererak the Archlich with Aluren over and over, so the game had not ended after
/// `MOST_TICKS`. The shortcut buttons have their own tests (`app_client_tests`, `shortcut`).
pub(super) fn is_shortcut(name: &str) -> bool {
    game_probe::agent::controls::is_shortcut(name)
}

/// Whether a button's locator names the Undo button.
pub(super) fn is_undo(locator: &str) -> bool {
    Control::Undo.is_button(locator)
}

impl Action {
    /// Whether this action presses the Undo button.
    pub(super) fn presses_undo(&self) -> bool {
        match self {
            Self::Press(target) | Self::PressTwice(target) | Self::Drag(_, target) => {
                is_undo(&target.locator)
            }
            _ => false,
        }
    }
}

/// Hands the client the device inputs of `action`.
pub(super) fn deliver(client: &mut Client, action: &Action, touch: bool) {
    let pointer = |phase, position| {
        Input::Device(DeviceInput::Pointer(Pointer {
            id: u8::from(touch),
            kind: if touch {
                PointerKind::Touch
            } else {
                PointerKind::Mouse
            },
            phase,
            position,
            button: Button::Primary,
            wheel: Vec2::ZERO,
            modifiers: Modifiers::default(),
        }))
    };
    let press = |client: &mut Client, at: Vec2| {
        if !touch {
            client.handle(pointer(PointerPhase::Move, at));
        }
        client.handle(pointer(PointerPhase::Down, at));
        client.handle(pointer(PointerPhase::Up, at));
    };
    match action {
        Action::Wait => {}
        Action::Press(target) | Action::Settings(target) => press(client, target.at),
        Action::PressTwice(target) => {
            press(client, target.at);
            press(client, target.at);
        }
        Action::Drag(from, to) => {
            if !touch {
                client.handle(pointer(PointerPhase::Move, from.at));
            }
            client.handle(pointer(PointerPhase::Down, from.at));
            client.handle(pointer(PointerPhase::Move, from.at.lerp(to.at, 0.5)));
            client.handle(pointer(PointerPhase::Move, to.at));
            client.handle(pointer(PointerPhase::Up, to.at));
        }
        Action::Nav(action) => {
            for phase in [NavPhase::Down, NavPhase::Up] {
                let event = NavEvent {
                    action: *action,
                    phase,
                };
                client.handle(Input::Device(DeviceInput::Nav(event)));
            }
        }
        Action::PadPress(button) => {
            for event in [PadEvent::Down(*button), PadEvent::Up(*button)] {
                client.handle(Input::Device(DeviceInput::Pad(event)));
            }
        }
        Action::PadMove(stick, direction) => {
            for phase in [NavPhase::Down, NavPhase::Up] {
                let event = PadEvent::Move(PadMove {
                    stick: *stick,
                    direction: *direction,
                    phase,
                });
                client.handle(Input::Device(DeviceInput::Pad(event)));
            }
        }
        Action::Disconnect { .. } => {
            client.handle(Input::Device(DeviceInput::Pad(PadEvent::Disconnected)));
        }
        Action::Reconnect { .. } => {
            client.handle(Input::Device(DeviceInput::Pad(PadEvent::Connected)));
        }
        Action::Pad(event) => client.handle(Input::Device(DeviceInput::Pad(*event))),
        Action::Key(code) => {
            for phase in [KeyPhase::Down, KeyPhase::Up] {
                client.handle(Input::Device(DeviceInput::Key(Key {
                    code: *code,
                    phase,
                    modifiers: Modifiers::default(),
                })));
            }
        }
    }
}
