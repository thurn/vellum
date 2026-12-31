//! The ordered setup catalog shared by Single Player, Host Game and the room.

use std::ops::RangeInclusive;

use vellum_messages::Msg;
use vellum_protocol::{
    COMMANDER_FORMAT, CONSTRUCTED_MODE, DANDAN_MODE, DECKS, MatchOptions, RANDOM_DECK, SelectedMode,
};

use super::{DEFAULT_OPPONENTS, SEATS, State};

/// The controls a mode supports. A mode with a shared library uses its first deck without a
/// picker. A match lets the player pick both decks. A mode that seats more than two is a pod,
/// where the session assigns the AI decks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Setup {
    Shared,
    Match,
    Pod,
}

/// A deck a mode offers: its key, which is local to the mode, and its name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeckEntry {
    pub key: &'static str,
    pub title: &'static str,
}

/// A destination carries its descriptor, so inserting a menu entry cannot change its meaning.
/// Two picks with the same id are the same destination.
#[derive(Clone, Copy, Debug)]
pub struct FormatPick {
    id: &'static str,
    title: fn() -> Msg,
    /// Empty for Constructed, whose decks are those of [`DECKS`].
    decks: &'static [DeckEntry],
    pub(super) setup: Setup,
    pub(super) opening_seats: u8,
    pub(super) min_seats: u8,
    pub(super) max_seats: u8,
}

impl PartialEq for FormatPick {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl Eq for FormatPick {}

/// The eligible modes in the two lists shared by Single Player and Host Game.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct ModeMenu {
    pub primary: Vec<FormatPick>,
    pub more: Vec<FormatPick>,
}

impl ModeMenu {
    /// Only the app's policy can promote a module. Constructed keeps its shipped position.
    #[must_use]
    pub fn new(available: &[FormatPick], promoted: &[String], switched_off: &[String]) -> Self {
        let mut eligible: Vec<_> = available
            .iter()
            .copied()
            .filter(|mode| !switched_off.iter().any(|id| id == mode.id()))
            .collect();
        let mut take = |id: &str| {
            let index = eligible.iter().position(|mode| mode.id() == id)?;
            Some(eligible.remove(index))
        };
        let mut primary: Vec<_> = promoted.iter().filter_map(|id| take(id)).collect();
        if let Some(constructed) = take(FormatPick::CONSTRUCTED.id()) {
            let after_shared = primary
                .iter()
                .position(|mode| mode.setup == Setup::Shared)
                .map_or(0, |index| index + 1);
            primary.insert(after_shared, constructed);
        }
        Self {
            primary,
            more: eligible,
        }
    }

    #[must_use]
    pub fn find(&self, id: &str) -> Option<FormatPick> {
        self.primary
            .iter()
            .chain(&self.more)
            .copied()
            .find(|mode| mode.id() == id)
    }

    /// The modes offered when the host assembles none, as tools and tests do: the built-in
    /// Constructed, and the modes whose decks old requests are read with.
    #[must_use]
    pub fn built_in() -> &'static Self {
        static MENU: std::sync::LazyLock<ModeMenu> = std::sync::LazyLock::new(|| {
            let recorded = |id: &'static str, title: fn() -> Msg, seats| {
                let choices = || DECKS.iter().filter(move |deck| deck.mode_id == id);
                let decks = choices().map(|deck| DeckEntry {
                    key: deck.key,
                    title: deck.title,
                });
                let shared = choices().any(|deck| deck.shared);
                FormatPick::new(id, title, decks.collect::<Vec<_>>().leak(), seats, shared)
            };
            let primary = [
                recorded(DANDAN_MODE, Msg::screen_dandan, 2..=2),
                Some(FormatPick::CONSTRUCTED),
                recorded(COMMANDER_FORMAT, Msg::screen_commander, SEATS),
            ];
            ModeMenu {
                primary: primary.into_iter().flatten().collect(),
                more: Vec::new(),
            }
        });
        &MENU
    }
}

impl FormatPick {
    pub const CONSTRUCTED: Self = Self {
        id: CONSTRUCTED_MODE,
        title: Msg::screen_constructed,
        decks: &[],
        setup: Setup::Match,
        opening_seats: 2,
        min_seats: *SEATS.start(),
        max_seats: *SEATS.end(),
    };

    /// The destination for an installed mode, or `None` for a mode that offers no deck.
    /// `decks` are in menu order, `seats` are the counts the mode can be played by, and
    /// `shared` says that all players draw from one library.
    #[must_use]
    pub fn new(
        id: &'static str,
        title: fn() -> Msg,
        decks: &'static [DeckEntry],
        seats: RangeInclusive<u8>,
        shared: bool,
    ) -> Option<Self> {
        if decks.is_empty() {
            return None;
        }
        let (min_seats, max_seats) = seats.into_inner();
        let setup = if shared {
            Setup::Shared
        } else if max_seats > 2 {
            Setup::Pod
        } else {
            Setup::Match
        };
        let opening_seats = match setup {
            Setup::Pod => (DEFAULT_OPPONENTS + 1).clamp(min_seats, max_seats),
            Setup::Shared | Setup::Match => min_seats,
        };
        Some(Self {
            id,
            title,
            decks,
            setup,
            opening_seats,
            min_seats,
            max_seats,
        })
    }

    #[must_use]
    pub fn id(self) -> &'static str {
        self.id
    }

    #[must_use]
    pub fn title(self) -> Msg {
        (self.title)()
    }

    /// Whether this is the built-in mode, the only one with match lengths and ante.
    pub(super) fn constructed(self) -> bool {
        self.id == CONSTRUCTED_MODE
    }

    pub(super) fn options(self, chosen: MatchOptions) -> MatchOptions {
        if self.constructed() {
            chosen
        } else {
            MatchOptions::default()
        }
    }

    pub(super) fn selected(self) -> SelectedMode {
        SelectedMode {
            id: self.id.to_owned(),
            options: std::collections::BTreeMap::new(),
            module: None,
        }
    }

    pub(super) fn picks(self) -> impl Iterator<Item = DeckPick> {
        let mode = self.id;
        let pick = move |key, title| DeckPick { mode, key, title };
        let random = self.constructed().then_some(DeckPick::RANDOM);
        let built_in = DECKS
            .iter()
            .filter(move |deck| deck.mode_id == mode && self.constructed())
            .map(move |deck| pick(deck.key, deck.title));
        let shown = if self.setup == Setup::Shared {
            1
        } else {
            self.decks.len()
        };
        let installed = self.decks.iter().take(shown);
        random
            .into_iter()
            .chain(built_in)
            .chain(installed.map(move |deck| pick(deck.key, deck.title)))
    }

    pub(super) fn pick(self, key: &str) -> Option<DeckPick> {
        self.picks().find(|pick| pick.key == key)
    }
}

/// A deck key is local to its mode. Neither part depends on display order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeckPick {
    mode: &'static str,
    key: &'static str,
    title: &'static str,
}

impl DeckPick {
    pub(super) const RANDOM: Self = Self {
        mode: CONSTRUCTED_MODE,
        key: RANDOM_DECK,
        title: "",
    };

    #[must_use]
    pub fn key(self) -> &'static str {
        self.key
    }

    pub(super) fn title(self, words: &game_table::words::Words) -> String {
        if self == Self::RANDOM {
            words.format(&Msg::screen_random_deck())
        } else {
            self.title.to_owned()
        }
    }
}

impl State {
    /// Solo and hosting start with the same deck. Only an untouched choice follows
    /// the first entry when the catalog changes.
    pub(super) fn chosen(&self, mode: FormatPick) -> Option<DeckPick> {
        self.decks
            .get(mode.id)
            .and_then(|pick| mode.pick(pick.key))
            .or_else(|| mode.picks().next())
    }

    /// The deck the AI opponent of a match plays.
    pub(super) fn opponent_chosen(&self, mode: FormatPick) -> Option<DeckPick> {
        self.opponent_decks
            .get(mode.id)
            .and_then(|pick| mode.pick(pick.key))
            .or_else(|| mode.picks().next())
    }

    /// How many AI opponents a pod of `mode` seats.
    pub(super) fn opponents_in(&self, mode: FormatPick) -> u8 {
        self.opponents.clamp(mode.min_seats - 1, mode.max_seats - 1)
    }

    pub(super) fn choose_deck(&mut self, pick: DeckPick, side: super::Side) {
        self.open = None;
        if self.format.setup == Setup::Shared || self.format.pick(pick.key) != Some(pick) {
            return;
        }
        match side {
            super::Side::Own => {
                self.decks.insert(pick.mode, pick);
            }
            super::Side::Opponent if self.format.setup == Setup::Match => {
                self.opponent_decks.insert(pick.mode, pick);
            }
            super::Side::Opponent => {}
        }
    }

    pub(super) fn restore_decks(&mut self, form: &super::Form, menu: &ModeMenu) {
        self.format = form.format;
        let constructed = FormatPick::CONSTRUCTED;
        if let Some(pick) = constructed.pick(&form.deck) {
            self.decks.insert(pick.mode, pick);
        } else if self.format == constructed
            && let Some(shared) = menu
                .primary
                .iter()
                .chain(&menu.more)
                .find(|mode| mode.setup == Setup::Shared && mode.pick(&form.deck).is_some())
        {
            // Older versions listed the shared deck under Constructed.
            self.format = *shared;
        }
        if let Some(pick) = menu
            .find(COMMANDER_FORMAT)
            .and_then(|mode| mode.pick(&form.commander))
        {
            self.decks.insert(pick.mode, pick);
        }
        if let Some(pick) = constructed.pick(&form.opponent_deck) {
            self.opponent_decks.insert(pick.mode, pick);
        }
    }
}

#[cfg(test)]
pub(super) mod stories {
    use super::*;

    pub const OUTSIDE: FormatPick = FormatPick {
        id: "outside",
        title: Msg::screen_multiplayer,
        decks: &[DeckEntry {
            key: "outside-deck",
            title: "Outside",
        }],
        setup: Setup::Shared,
        opening_seats: 2,
        min_seats: 2,
        max_seats: 2,
    };

    #[derive(serde::Deserialize)]
    struct Policy {
        main_menu: Vec<String>,
        switched_off: Vec<String>,
    }

    pub fn menu(ids: &[String], decks_for: &[String]) -> Result<ModeMenu, String> {
        let policy: Policy = serde_json::from_str(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../data/modules.json"
        )))
        .unwrap();
        let mut modes = ModeMenu::built_in().primary.clone();
        if let Some(id) = ids.iter().find(|id| *id != OUTSIDE.id()) {
            return Err(format!("unknown story descriptor {id}"));
        }
        if let Some(id) = decks_for.iter().find(|id| !ids.contains(id)) {
            return Err(format!("deck without installed descriptor {id}"));
        }
        // A mode without a deck is not a destination.
        if !decks_for.is_empty() {
            modes.push(OUTSIDE);
        }
        Ok(ModeMenu::new(
            &modes,
            &policy.main_menu,
            &policy.switched_off,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DECKS_OF_A_POD: &[DeckEntry] = &[
        DeckEntry {
            key: "second",
            title: "Second",
        },
        DeckEntry {
            key: "first",
            title: "First",
        },
    ];

    #[test]
    fn menu_picks_follow_the_modes_order_and_seats() {
        let pod =
            FormatPick::new("pod", Msg::screen_multiplayer, DECKS_OF_A_POD, 4..=4, false).unwrap();
        assert_eq!(
            pod.picks().map(DeckPick::key).collect::<Vec<_>>(),
            ["second", "first"]
        );
        assert!(pod.pick(RANDOM_DECK).is_none());
        assert_eq!(State::default().opponents_in(pod), 3);
        assert!(FormatPick::new("empty", Msg::screen_multiplayer, &[], 2..=2, false).is_none());
    }
}
