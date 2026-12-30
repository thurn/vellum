//! The built-in deck choices exposed by the compatibility readers.

use crate::{
    CONSTRUCTED_MODE, DANDAN_MODE, ModeError, SelectedMode, StartRequest, multiplayer::RoomView,
};

/// The deck key that asks the session to pick one of the constructed decks of [`DECKS`] from
/// the game's seed, so that a seed replays the same decks.
pub const RANDOM_DECK: &str = "random";

/// A deck a player can start a game with.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeckChoice {
    /// The key a [`crate::StartRequest::deck`] names it by.
    pub key: &'static str,
    /// The stable mode that owns this key.
    pub mode_id: &'static str,
    /// What the start screen calls it.
    pub title: &'static str,
    /// The subtitle shown under "New Game" when this deck is chosen and shared. A game of
    /// constructed decks is subtitled with both decks instead.
    pub subtitle: &'static str,
    /// Whether both players draw from one shared library, as in the shared-deck format.
    pub shared: bool,
    /// The format a deck is built for when it is not constructed or shared, by the name a
    /// [`crate::StartRequest::format`] gives it (`"commander"`): such a deck plays only in its
    /// format, against the other decks of it. None for a constructed or shared deck.
    pub format: Option<&'static str>,
}

/// The [`crate::StartRequest::format`] and [`DeckChoice::format`] name of Commander.
pub const COMMANDER_FORMAT: &str = "commander";

/// Legacy named decks for compatibility readers and standalone tools.
pub const DECKS: [DeckChoice; 13] = [
    // Keep the old key available when reading requests that predate explicit mode IDs.
    DeckChoice {
        key: "forgetful-fish",
        mode_id: DANDAN_MODE,
        title: "Dandân",
        subtitle: "Dandân · shared deck",
        shared: true,
        format: None,
    },
    DeckChoice {
        key: "dimir-hogaak",
        mode_id: CONSTRUCTED_MODE,
        title: "Dimir Hogaak",
        subtitle: "Dimir Hogaak mirror",
        shared: false,
        format: None,
    },
    DeckChoice {
        key: "legacy-omni-aluren",
        mode_id: CONSTRUCTED_MODE,
        title: "Omni-Aluren",
        subtitle: "Omni-Aluren mirror",
        shared: false,
        format: None,
    },
    DeckChoice {
        key: "legacy-jeskai-control",
        mode_id: CONSTRUCTED_MODE,
        title: "Jeskai Control",
        subtitle: "Jeskai Control mirror",
        shared: false,
        format: None,
    },
    DeckChoice {
        key: "legacy-deadguy-ale",
        mode_id: CONSTRUCTED_MODE,
        title: "Deadguy Ale",
        subtitle: "Deadguy Ale mirror",
        shared: false,
        format: None,
    },
    DeckChoice {
        key: "legacy-eldrazi-aggro",
        mode_id: CONSTRUCTED_MODE,
        title: "Eldrazi Aggro",
        subtitle: "Eldrazi Aggro mirror",
        shared: false,
        format: None,
    },
    DeckChoice {
        key: "legacy-lands",
        mode_id: CONSTRUCTED_MODE,
        title: "Lands",
        subtitle: "Lands mirror",
        shared: false,
        format: None,
    },
    DeckChoice {
        key: "legacy-badgermole-elves",
        mode_id: CONSTRUCTED_MODE,
        title: "Badgermole Elves",
        subtitle: "Badgermole Elves mirror",
        shared: false,
        format: None,
    },
    DeckChoice {
        key: "legacy-doomsday",
        mode_id: CONSTRUCTED_MODE,
        title: "Doomsday",
        subtitle: "Doomsday mirror",
        shared: false,
        format: None,
    },
    // Older readers and test clients still recognize the historical Commander keys.
    DeckChoice {
        key: "commander-adeline",
        mode_id: COMMANDER_FORMAT,
        title: "Adeline",
        subtitle: "Adeline · Commander",
        shared: false,
        format: Some(COMMANDER_FORMAT),
    },
    DeckChoice {
        key: "commander-urza",
        mode_id: COMMANDER_FORMAT,
        title: "Urza",
        subtitle: "Urza · Commander",
        shared: false,
        format: Some(COMMANDER_FORMAT),
    },
    DeckChoice {
        key: "commander-reki",
        mode_id: COMMANDER_FORMAT,
        title: "Reki",
        subtitle: "Reki · Commander",
        shared: false,
        format: Some(COMMANDER_FORMAT),
    },
    DeckChoice {
        key: "commander-griselbrand",
        mode_id: COMMANDER_FORMAT,
        title: "Griselbrand",
        subtitle: "Griselbrand · Commander",
        shared: false,
        format: Some(COMMANDER_FORMAT),
    },
];

// Keep catalog selection outside the set of sources hashed into the core wire schema.
fn explicit_mode_id<'a>(
    mode: Option<&'a SelectedMode>,
    format: Option<&str>,
) -> Result<Option<&'a str>, ModeError> {
    let legacy = match format {
        Some(CONSTRUCTED_MODE) => Some(CONSTRUCTED_MODE),
        Some(COMMANDER_FORMAT) => Some(COMMANDER_FORMAT),
        Some(DANDAN_MODE | "sharedDeck") => Some(DANDAN_MODE),
        Some(unknown) => return Err(ModeError::UnknownMode(unknown.to_owned())),
        None => None,
    };
    let current = mode.map(|mode| mode.id.as_str());
    if let (Some(selected), Some(legacy)) = (current, legacy)
        && selected != legacy
    {
        return Err(ModeError::ContradictoryMode {
            selected: selected.to_owned(),
            legacy: legacy.to_owned(),
        });
    }
    Ok(current.or(legacy))
}

impl StartRequest {
    /// Read an explicit current or historical mode ID without consulting a deck catalog.
    pub fn requested_mode_id(&self) -> Result<Option<&str>, ModeError> {
        explicit_mode_id(self.mode.as_ref(), self.format.as_deref())
    }
}

impl RoomView {
    /// Read the current or legacy mode ID. The selected mode supplies the deck catalog.
    pub fn requested_mode_id(&self) -> Result<&str, ModeError> {
        let format = (!self.format.is_empty()).then_some(self.format.as_str());
        explicit_mode_id(self.mode.as_ref(), format)?.ok_or(ModeError::MissingMode)
    }
}
