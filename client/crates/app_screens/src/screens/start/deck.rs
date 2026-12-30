//! The ordered setup catalog shared by Single Player, Host Game and the room.

use vellum_messages::{MessageId, Msg};
use vellum_protocol::{
    COMMANDER_FORMAT, CONSTRUCTED_MODE, DANDAN_MODE, DECKS, DeckChoice, MatchOptions, RANDOM_DECK,
    SelectedMode,
};

use super::{DEFAULT_OPPONENTS, SEATS, State};

/// The controls a mode supports. Shared games use the first deck without a picker.
/// A match lets the player pick both decks. In a pod the session assigns AI decks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Setup {
    Shared,
    Match,
    Pod,
}

/// A destination carries its descriptor, so inserting a menu entry cannot change its meaning.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FormatPick {
    id: &'static str,
    label: MessageId,
    shared_deck: Option<&'static str>,
    installed_decks: Option<&'static [&'static str]>,
    pub(super) setup: Setup,
    pub(super) opening_seats: u8,
    pub(super) max_seats: u8,
}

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

    #[must_use]
    pub fn built_in() -> &'static Self {
        static MENU: std::sync::LazyLock<ModeMenu> = std::sync::LazyLock::new(|| ModeMenu {
            primary: FormatPick::offered().collect(),
            more: Vec::new(),
        });
        &MENU
    }
}

impl FormatPick {
    pub const DANDAN: Self = Self {
        id: DANDAN_MODE,
        label: MessageId::ScreenDandan,
        shared_deck: Some("forgetful-fish"),
        installed_decks: None,
        setup: Setup::Shared,
        opening_seats: 2,
        max_seats: 2,
    };
    pub const CONSTRUCTED: Self = Self {
        id: CONSTRUCTED_MODE,
        label: MessageId::ScreenConstructed,
        shared_deck: None,
        installed_decks: None,
        setup: Setup::Match,
        opening_seats: 2,
        max_seats: *SEATS.end(),
    };
    pub const COMMANDER: Self = Self {
        id: COMMANDER_FORMAT,
        label: MessageId::ScreenCommander,
        shared_deck: None,
        installed_decks: None,
        setup: Setup::Pod,
        opening_seats: DEFAULT_OPPONENTS + 1,
        max_seats: *SEATS.end(),
    };

    #[must_use]
    pub fn id(self) -> &'static str {
        self.id
    }

    #[must_use]
    pub fn title(self) -> Msg {
        Msg::Id(self.label, Vec::new())
    }

    /// Bind the controls to the installed rules' deck order and seat limit.
    #[must_use]
    pub fn installed(mut self, decks: &'static [&'static str], max_seats: u8) -> Option<Self> {
        let &first = decks.first()?;
        match self.setup {
            Setup::Shared => self.shared_deck = Some(first),
            Setup::Pod => self.installed_decks = Some(decks),
            Setup::Match => return None,
        }
        self.max_seats = max_seats;
        Some(self)
    }

    /// Only modes with a deck in this build can open a game.
    pub fn offered() -> impl Iterator<Item = Self> {
        CATALOG.formats()
    }

    #[must_use]
    pub fn find(id: &str) -> Option<Self> {
        Self::offered().find(|mode| mode.id == id)
    }

    pub(super) fn options(self, chosen: MatchOptions) -> MatchOptions {
        if self.setup == Setup::Match {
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
        CATALOG.picks(self)
    }

    pub(super) fn pick(self, key: &str) -> Option<DeckPick> {
        self.picks().find(|pick| pick.key == key)
    }
}

struct Catalog<'a> {
    modes: &'a [FormatPick],
    decks: &'a [DeckChoice],
}

const CATALOG: Catalog<'static> = Catalog {
    modes: &[
        FormatPick::DANDAN,
        FormatPick::CONSTRUCTED,
        FormatPick::COMMANDER,
    ],
    decks: &DECKS,
};

impl Catalog<'_> {
    fn formats(&self) -> impl Iterator<Item = FormatPick> {
        self.modes
            .iter()
            .copied()
            .filter(|mode| self.decks.iter().any(|deck| deck.mode_id == mode.id))
    }

    fn picks(&self, mode: FormatPick) -> impl Iterator<Item = DeckPick> {
        let random = (mode.setup == Setup::Match).then_some(DeckPick::RANDOM);
        let shared = mode.shared_deck.map(|key| DeckPick {
            mode: mode.id,
            key,
            label: Some(mode.label),
        });
        let named = self
            .decks
            .iter()
            .filter(move |deck| {
                mode.installed_decks.is_none() && !deck.shared && deck.mode_id == mode.id
            })
            .map(|deck| DeckPick {
                mode: deck.mode_id,
                key: deck.key,
                label: None,
            });
        let installed = mode
            .installed_decks
            .into_iter()
            .flatten()
            .map(move |&key| DeckPick {
                mode: mode.id,
                key,
                label: None,
            });
        random
            .into_iter()
            .chain(shared)
            .chain(named)
            .chain(installed)
    }
}

/// A deck key is local to its mode. Neither part depends on display order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DeckPick {
    mode: &'static str,
    key: &'static str,
    label: Option<MessageId>,
}

impl DeckPick {
    pub(super) const RANDOM: Self = Self {
        mode: CONSTRUCTED_MODE,
        key: RANDOM_DECK,
        label: None,
    };

    #[must_use]
    pub fn key(self) -> &'static str {
        self.key
    }

    pub(super) fn title(self, words: &game_table::words::Words) -> String {
        if self == Self::RANDOM {
            return words.format(&Msg::screen_random_deck());
        }
        if let Some(label) = self.label {
            return words.format(&Msg::Id(label, Vec::new()));
        }
        CATALOG
            .decks
            .iter()
            .find(|deck| deck.mode_id == self.mode && deck.key == self.key)
            .map_or(self.key, |deck| deck.title)
            .to_owned()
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

    pub(super) fn choose_deck(&mut self, pick: DeckPick, side: super::Side) {
        self.open = None;
        if self.format.setup == Setup::Shared || self.format.pick(pick.key) != Some(pick) {
            return;
        }
        match side {
            super::Side::Own => {
                self.decks.insert(pick.mode, pick);
            }
            super::Side::Opponent if self.format.setup == Setup::Match => self.opponent_deck = pick,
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
                .find(|mode| mode.shared_deck == Some(form.deck.as_str()))
        {
            // Older versions listed the shared deck under Constructed.
            self.format = *shared;
        }
        if let Some(pick) = menu
            .find(FormatPick::COMMANDER.id())
            .and_then(|mode| mode.pick(&form.commander))
        {
            self.decks.insert(pick.mode, pick);
        }
        if let Some(pick) = constructed.pick(&form.opponent_deck) {
            self.opponent_deck = pick;
        }
    }
}

#[cfg(test)]
pub(super) mod stories {
    use super::*;

    pub const OUTSIDE: FormatPick = FormatPick {
        id: "outside",
        label: MessageId::ScreenMultiplayer,
        ..FormatPick::DANDAN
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
        let mut modes = CATALOG.modes.to_vec();
        let mut decks = DECKS.to_vec();
        for id in ids {
            if id != OUTSIDE.id() {
                return Err(format!("unknown story descriptor {id}"));
            }
            modes.push(OUTSIDE);
        }
        for id in decks_for {
            if !ids.contains(id) {
                return Err(format!("deck without installed descriptor {id}"));
            }
            decks.push(DeckChoice {
                mode_id: OUTSIDE.id(),
                key: "outside-deck",
                ..DECKS[0]
            });
        }
        let catalog = Catalog {
            modes: &modes,
            decks: &decks,
        };
        Ok(ModeMenu::new(
            &catalog.formats().collect::<Vec<_>>(),
            &policy.main_menu,
            &policy.switched_off,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn installed_commander_picks_follow_the_rules_order() {
        let pod = FormatPick::COMMANDER
            .installed(&["commander-reki", "commander-adeline"], 6)
            .unwrap();
        assert_eq!(
            pod.picks().map(DeckPick::key).collect::<Vec<_>>(),
            ["commander-reki", "commander-adeline"]
        );
        assert!(pod.pick("commander-urza").is_none());
    }

    #[test]
    fn menu_catalog_keeps_keys_across_reordering_and_omits_unsupported_modes() {
        let pod = FormatPick::COMMANDER;
        let chosen = pod.pick("commander-urza").unwrap();
        let mut decks = DECKS;
        decks.reverse();
        let modes = [pod, FormatPick::CONSTRUCTED, FormatPick::DANDAN];
        let reordered = Catalog {
            modes: &modes,
            decks: &decks,
        };
        assert_eq!(reordered.formats().collect::<Vec<_>>(), modes);
        assert_ne!(reordered.picks(pod).next(), pod.picks().next());
        assert!(reordered.picks(pod).any(|pick| pick == chosen));
        assert_eq!(chosen.key(), "commander-urza");

        let only_pod: Vec<_> = decks
            .into_iter()
            .filter(|deck| deck.mode_id == pod.id())
            .collect();
        let limited = Catalog {
            modes: &modes,
            decks: &only_pod,
        };
        assert_eq!(limited.formats().collect::<Vec<_>>(), [pod]);
        assert!(pod.pick(RANDOM_DECK).is_none());
        assert!(pod.pick("dimir-hogaak").is_none());
    }
}
