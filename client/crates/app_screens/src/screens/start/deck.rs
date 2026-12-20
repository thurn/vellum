//! Format and deck selections for the start screen's new-game form.

use vellum_protocol::{COMMANDER_FORMAT, DECKS, DeckChoice, RANDOM_DECK};

/// The format of the game the screen starts. Draft has no game yet, so it is a page of the
/// menu (`menu::Page::Draft`) rather than a format.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FormatPick {
    /// The two-player game in which both players draw from one shared library.
    Dandan,
    /// A game of fixed decklists between two players.
    #[default]
    Constructed,
    /// A game of the human against one to five AI seats, each with a Commander deck.
    Commander,
}

impl FormatPick {
    /// The formats in the order the format selector lists them, after Draft.
    pub const ALL: [Self; 3] = [Self::Dandan, Self::Constructed, Self::Commander];

    /// What the format selector and the deck screen's title call this format.
    #[must_use]
    pub fn title(self) -> vellum_messages::Msg {
        use vellum_messages::Msg;
        match self {
            Self::Dandan => Msg::screen_dandan(),
            Self::Constructed => Msg::screen_constructed(),
            Self::Commander => Msg::screen_commander(),
        }
    }
}

/// A deck a dropdown of the start screen offers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeckPick {
    /// One of the constructed decks of `DECKS`, which the session picks from the game's seed
    /// (`RANDOM_DECK`).
    Random,
    /// The deck at this index of `DECKS`.
    At(usize),
}

impl DeckPick {
    /// The key a start request names this deck by.
    #[must_use]
    pub fn key(self) -> &'static str {
        match self.deck() {
            Some(deck) => deck.key,
            None => RANDOM_DECK,
        }
    }

    /// The pick a start request's `key` names, if this version offers it.
    #[must_use]
    pub fn of_key(key: &str) -> Option<Self> {
        if key == RANDOM_DECK {
            return Some(Self::Random);
        }
        DECKS.iter().position(|deck| deck.key == key).map(Self::At)
    }

    /// The deck of `DECKS` picked, or `None` for a random one.
    #[must_use]
    pub fn deck(self) -> Option<DeckChoice> {
        match self {
            Self::Random => None,
            Self::At(at) => DECKS.get(at).copied(),
        }
    }

    /// Whether this is a deck built for the Commander format.
    #[must_use]
    pub fn is_commander(self) -> bool {
        self.deck()
            .is_some_and(|deck| deck.format == Some(COMMANDER_FORMAT))
    }

    /// The shared deck of `DECKS`, which the Dandân format plays.
    pub(super) fn first_shared() -> Self {
        DECKS
            .iter()
            .position(|deck| deck.shared)
            .map_or(Self::Random, Self::At)
    }

    /// The first Commander deck of `DECKS`, which the Commander format opens with.
    pub(super) fn first_commander() -> Self {
        DECKS
            .iter()
            .position(|deck| deck.format == Some(COMMANDER_FORMAT))
            .map_or(Self::Random, Self::At)
    }

    /// Whether this is the one library both players draw from.
    pub(super) fn shared(self) -> bool {
        self.deck().is_some_and(|deck| deck.shared)
    }
}
