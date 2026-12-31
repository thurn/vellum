//! The Settings card's messages and transient state. Saved settings are view inputs.

mod view;

pub(super) use view::CREDITS;
pub use view::{GEAR_INSET, corner, describe_binding};

use std::sync::Arc;

use super::Screen;
use crate::settings::{ScreenSettings, Setting};
use game_table::profiles::Profile;
use game_table::table::Window;
use game_table::words::Words;
use kit_base::data::Data;
use kit_scene::rebinds::{Device, Overrides};
use kit_scene::{Context, Feature, SizeClass};
use kit_ui::element::{Action, Element};
use vellum_messages::Msg;

pub struct SettingsSheet;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct State {
    /// Whether the host's renderer cannot draw Enhanced.
    pub enhanced_unavailable: bool,
    /// The list open over the other settings.
    pub dropdown: Option<Dropdown>,
    pub info: Option<Info>,
    /// The commit the app was built from, which the host supplies, shown on the About page and the game menu's foot.
    pub build: Option<&'static str>,
}

/// The field owns the popup even when its choices depend on the window mode.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dropdown {
    Quality,
    FpsLimit,
    Resolution,
    FontScale,
    ReduceMotion,
    Language,
}

impl State {
    /// About and the game menu show the first seven characters when the
    /// host knows the commit from which it built this app.
    #[must_use]
    pub fn short_commit(&self) -> Option<&'static str> {
        self.build.filter(|commit| *commit != "unknown")?.get(..7)
    }
}

/// A setting with an information button, whose card says what the setting sends off the
/// machine and why. Other settings say enough in their names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Info {
    CrashReports,
    GameplayLogs,
}

impl Info {
    pub const ALL: [Self; 2] = [Self::CrashReports, Self::GameplayLogs];
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::CrashReports => "crash-reports",
            Self::GameplayLogs => "gameplay-logs",
        }
    }
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|info| info.name() == name)
    }
    /// The card's words. They describe what `vellum_telemetry` sends under each switch.
    fn explanation(self) -> Msg {
        match self {
            Self::CrashReports => Msg::screen_crash_reports_info(),
            Self::GameplayLogs => Msg::screen_gameplay_logs_info(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Message {
    Open,
    Close,
    Change(Setting),
    EnhancedAvailable(bool),
    Dropdown(Dropdown),
    Info(Info),
    /// Opens the website's privacy policy in the browser.
    PrivacyPolicy,
    /// The commit the app was built from.
    Build(&'static str),
    /// Starts capturing a new binding for a cell of the Input section, or confirms a pending conflict.
    Bind {
        action: String,
        device: Device,
    },
    /// Restores the Input section's keyboard and controller defaults.
    ResetInput,
    /// Closes the open lists when navigation replaces or closes the card.
    Reset,
}

pub enum Command {}

pub enum Request {
    Open,
    Close,
    Change(Setting),
    Bind { action: String, device: Device },
    ResetInput,
    PrivacyPolicy,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BindingTarget {
    pub action: String,
    pub device: Device,
}

/// The Input section can edit only one binding at a time. A new edit
/// replaces the previous prompt or notice.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum InputSectionState {
    #[default]
    Idle,
    Capturing(BindingTarget),
    Conflict {
        target: BindingTarget,
        binding: String,
        notice: String,
    },
    Saved {
        action: String,
        notice: String,
    },
    Reset(String),
}

impl InputSectionState {
    /// A second press on the same cell confirms taking the binding from its owner.
    pub fn conflict(
        target: BindingTarget,
        binding: String,
        owner_label: &str,
        words: &Words,
        mac: bool,
    ) -> Self {
        let shown = view::describe_binding(words, target.device, &binding, mac);
        let notice = words.format(&Msg::screen_input_conflict(
            owner_label,
            shown.as_deref().unwrap_or(&binding),
        ));
        Self::Conflict {
            target,
            binding,
            notice,
        }
    }

    /// Reset has its own row after the actions.
    fn notice_for(&self, row: Option<&str>) -> Option<&str> {
        let (action, notice) = match self {
            Self::Idle | Self::Capturing(_) => return None,
            Self::Conflict { target, notice, .. } => (Some(target.action.as_str()), notice),
            Self::Saved { action, notice } => (Some(action.as_str()), notice),
            Self::Reset(notice) => (None, notice),
        };
        (action == row).then_some(notice)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Inputs {
    pub window: Window,
    /// Turns the sheet's messages into text.
    pub words: Words,
    pub screen: Screen,
    pub settings: ScreenSettings,
    pub layout: Layout,
    /// Supplies the Input section's default actions.
    pub data: Arc<Data>,
    /// The player's saved shortcuts.
    pub input: Overrides,
    /// Capture, conflict and notice state for the Input section.
    pub input_section: InputSectionState,
    /// Whether the keys are written as the Mac writes them.
    pub mac: bool,
    /// Whether the host is a phone or tablet, whose operating system decides the window and the
    /// frame rate.
    pub handheld: bool,
}

/// The size-dependent controls for this window.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    size_class: SizeClass,
}

impl Layout {
    #[must_use]
    pub fn new(profile: Profile<'_>) -> Self {
        Self {
            size_class: profile.size_class(),
        }
    }
}

impl Feature for SettingsSheet {
    const SOURCE: &'static str = file!();

    type State = State;
    type Message = Message;
    type Inputs<'a> = Inputs;
    type ViewKey = (Inputs, State);
    type Command = Command;
    type Request = Request;

    fn update(
        state: &mut State,
        message: &Message,
        context: &mut Context<'_, Command, Request>,
    ) -> bool {
        match message {
            Message::Open => context.request(Request::Open),
            Message::Close => context.request(Request::Close),
            Message::Change(setting) => {
                context.request(Request::Change(*setting));
                return state.dropdown.take().is_some();
            }
            Message::Dropdown(field) => {
                state.dropdown = (state.dropdown != Some(*field)).then_some(*field);
                return true;
            }
            Message::EnhancedAvailable(available) => {
                let unavailable = !*available;
                return std::mem::replace(&mut state.enhanced_unavailable, unavailable)
                    != unavailable;
            }
            Message::Info(info) => {
                state.info = (state.info != Some(*info)).then_some(*info);
                return true;
            }
            Message::Build(commit) => {
                return state.build.replace(commit) != Some(commit);
            }
            Message::Bind { action, device } => context.request(Request::Bind {
                action: action.clone(),
                device: *device,
            }),
            Message::ResetInput => context.request(Request::ResetInput),
            Message::PrivacyPolicy => context.request(Request::PrivacyPolicy),
            Message::Reset => return state.dropdown.take().is_some(),
        }
        false
    }

    fn view_key(state: &State, inputs: &Inputs) -> (Inputs, State) {
        (inputs.clone(), *state)
    }

    fn view(state: &State, inputs: Inputs) -> Element {
        view::settings(state, &inputs)
    }
}

/// The level carried by a slider action, and the setting its next value changes.
#[must_use]
pub fn slider_setting(action: &Action) -> Option<Setting> {
    let Message::Change(setting) = action.downcast_ref::<Message>()? else {
        return None;
    };
    Some(*setting)
}
