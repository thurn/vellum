//! Destinations inside the start screen. The client owns the return path. Form
//! edits stay in their feature slots for the lifetime of the visit.

use super::FormatPick;
use crate::screens::{Screen, amethyst::Topic as AmethystTopic, tools::Tool};
use vellum_messages::Msg;

/// What the installed host removes after the player confirms.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Uninstall {
    Mac,
    Windows,
    Linux,
}

impl Uninstall {
    #[must_use]
    pub fn warning(self) -> Msg {
        match self {
            Self::Mac => Msg::screen_uninstall_mac(),
            Self::Windows => Msg::screen_uninstall_windows(),
            Self::Linux => Msg::screen_uninstall_linux(),
        }
    }
}

/// Details supplied by the running host. An unpackaged build may provide
/// just a commit, and a story need not specify either value.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Build {
    pub version: Option<u64>,
    pub uninstall: Option<Uninstall>,
    pub commit: Option<&'static str>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    Home,
    /// Single Player lists Draft followed by the available modes.
    SinglePlayer,
    MoreSinglePlayer,
    /// The deck screen of one format, where the player chooses decks and the AI's effort and
    /// starts a game.
    Format(FormatPick),
    /// The page Draft opens, which says that Draft has no game yet.
    Draft,
    /// The page for playing with friends: host a game, join one by its invite, and the
    /// player's name.
    Multiplayer,
    /// The host's setup card under Multiplayer: the format, the seats and the host's deck.
    HostGame,
    MoreHostGame,
    /// The room of a game with several human players, which the host and each guest see.
    Room,
    /// The Attraction deck and sticker sheets that go with the deck of the setup it opens from.
    Supplements,
    About,
    ConfirmUninstall(Uninstall),
    /// The top-level overview page of the Amethyst design system gallery.
    Amethyst,
    /// A topic detail page linked from the Amethyst design system gallery.
    AmethystTopic(AmethystTopic),
    DeveloperTools,
    /// Settings for testing the app, under Developer Tools.
    DeveloperSettings,
    Tool(Tool),
}

impl Page {
    /// Tools reuse the menu navigation stack while keeping their public routes.
    #[must_use]
    pub fn screen(self) -> Screen {
        if let Self::Tool(tool) = self {
            tool.screen()
        } else {
            Screen::Start
        }
    }

    /// The same message names the button on the parent and the page it opens.
    #[must_use]
    pub fn title(self) -> Msg {
        match self {
            Self::Home => Msg::screen_vellum(),
            Self::SinglePlayer => Msg::screen_single_player(),
            Self::Format(format) => format.title(),
            Self::MoreSinglePlayer | Self::MoreHostGame => Msg::hud_control_more(),
            Self::Draft => Msg::screen_draft(),
            Self::Multiplayer => Msg::screen_multiplayer(),
            Self::HostGame => Msg::screen_host_game(),
            Self::Room => Msg::screen_room(),
            Self::Supplements => Msg::screen_supplements(),
            Self::About => Msg::screen_about(),
            Self::ConfirmUninstall(_) => Msg::screen_uninstall_title(),
            Self::Amethyst => Msg::screen_amethyst(),
            Self::AmethystTopic(topic) => topic.title(),
            Self::DeveloperTools => Msg::screen_developer_tools(),
            Self::DeveloperSettings => Msg::screen_developer_settings(),
            Self::Tool(tool) => tool.title(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuAction {
    Visit(Page),
    Quit,
    Uninstall,
    /// Opens the website's privacy policy in the browser.
    PrivacyPolicy,
    Back,
}

/// Name of the scrollable region whose position follows the current page.
pub use kit_ui::widgets::amethyst::BODY;
