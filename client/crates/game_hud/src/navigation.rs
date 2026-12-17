//! The client routes and sheets named by navigation controls.

/// A screen of the client: the web interface's routes (`Main` in `ui/src/App.tsx`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Screen {
    /// The start screen, where a game is started.
    Start,
    /// A game, from its opening hand to its end.
    Game,
    /// The card gallery.
    Gallery,
    /// The testing screen.
    Testing,
}

impl Screen {
    pub const ALL: [Self; 4] = [Self::Start, Self::Game, Self::Gallery, Self::Testing];

    /// The screen's name, as `data/client/screens.json` writes it.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::Game => "game",
            Self::Gallery => "gallery",
            Self::Testing => "testing",
        }
    }
}

/// A sheet: what opens over a screen and closes again without leaving it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sheet {
    Settings,
    BugReport,
    /// The question, asked once before the first match, whether crash reports and gameplay
    /// logs may be sent.
    Analytics,
    /// The game menu: the card of the game's actions that the gear or the Menu button opens.
    GameMenu,
}

impl Sheet {
    pub const ALL: [Self; 4] = [
        Self::Settings,
        Self::BugReport,
        Self::Analytics,
        Self::GameMenu,
    ];

    /// The sheet's name, as `data/client/screens.json` writes it.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Settings => "settings",
            Self::BugReport => "bug-report",
            Self::Analytics => "analytics",
            Self::GameMenu => "game-menu",
        }
    }
}
