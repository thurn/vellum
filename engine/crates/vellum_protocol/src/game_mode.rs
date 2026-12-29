//! Stable setup selections shared by start requests and multiplayer rooms.

use std::collections::BTreeMap;
use std::fmt;

use serde::de::{Error, MapAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};

use crate::{COMMANDER_FORMAT, DeckChoice, RANDOM_DECK, StartRequest};

pub const CONSTRUCTED_MODE: &str = "constructed";
pub const DANDAN_MODE: &str = "dandan";

/// The compatibility data for the selected module. Constructed has no module.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModuleCompatibility {
    pub save_version: u32,
    pub fingerprint: String,
}

/// The mode ID, its setup options, and the compatibility data of its module.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SelectedMode {
    pub id: String,
    #[serde(
        default,
        deserialize_with = "read_options",
        skip_serializing_if = "BTreeMap::is_empty"
    )]
    pub options: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub module: Option<ModuleCompatibility>,
}

fn read_options<'de, D: Deserializer<'de>>(input: D) -> Result<BTreeMap<String, String>, D::Error> {
    struct Options;

    impl<'de> Visitor<'de> for Options {
        type Value = BTreeMap<String, String>;

        fn expecting(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
            out.write_str("a map of unique option names to strings")
        }

        fn visit_map<M: MapAccess<'de>>(self, mut entries: M) -> Result<Self::Value, M::Error> {
            let mut options = BTreeMap::new();
            while let Some((key, value)) = entries.next_entry::<String, String>()? {
                match options.entry(key) {
                    std::collections::btree_map::Entry::Vacant(entry) => {
                        entry.insert(value);
                    }
                    std::collections::btree_map::Entry::Occupied(entry) => {
                        return Err(M::Error::custom(format!(
                            "duplicate option {:?}",
                            entry.key()
                        )));
                    }
                }
            }
            Ok(options)
        }
    }

    input.deserialize_map(Options)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ModeError {
    MissingMode,
    UnknownMode(String),
    UnknownDeck(String),
    DuplicateDeck(String),
    ContradictoryMode { selected: String, legacy: String },
    UnexpectedModule,
}

impl fmt::Display for ModeError {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingMode => out.write_str("the mode is missing"),
            Self::UnknownMode(id) => write!(out, "unknown mode {id:?}"),
            Self::UnknownDeck(key) => write!(out, "unknown deck {key:?} for this mode"),
            Self::DuplicateDeck(key) => write!(out, "duplicate deck key {key:?}"),
            Self::ContradictoryMode { selected, legacy } => {
                write!(
                    out,
                    "mode {selected:?} conflicts with legacy format {legacy:?}"
                )
            }
            Self::UnexpectedModule => out.write_str("Constructed does not use a module"),
        }
    }
}

impl std::error::Error for ModeError {}

fn legacy_mode(format: &str) -> Result<&'static str, ModeError> {
    match format {
        CONSTRUCTED_MODE => Ok(CONSTRUCTED_MODE),
        COMMANDER_FORMAT => Ok(COMMANDER_FORMAT),
        DANDAN_MODE | "sharedDeck" => Ok(DANDAN_MODE),
        _ => Err(ModeError::UnknownMode(format.to_owned())),
    }
}

fn unique_deck<'a>(
    mut matches: impl Iterator<Item = &'a DeckChoice>,
    key: &str,
) -> Result<&'a DeckChoice, ModeError> {
    let deck = matches
        .next()
        .ok_or_else(|| ModeError::UnknownDeck(key.to_owned()))?;
    if matches.next().is_some() {
        return Err(ModeError::DuplicateDeck(key.to_owned()));
    }
    Ok(deck)
}

impl SelectedMode {
    pub(crate) fn resolve(
        current: Option<&Self>,
        format: Option<&str>,
        implicit: Option<&str>,
        decks: &[DeckChoice],
    ) -> Result<Self, ModeError> {
        let legacy = format.map(legacy_mode).transpose()?;
        let id = current
            .map(|mode| mode.id.as_str())
            .or(legacy)
            .or(implicit)
            .ok_or(ModeError::MissingMode)?;
        if id != CONSTRUCTED_MODE && !decks.iter().any(|deck| deck.mode_id == id) {
            return Err(ModeError::UnknownMode(id.to_owned()));
        }
        if let Some(legacy) = legacy
            && legacy != id
        {
            return Err(ModeError::ContradictoryMode {
                selected: id.to_owned(),
                legacy: legacy.to_owned(),
            });
        }
        if id == CONSTRUCTED_MODE && current.is_some_and(|mode| mode.module.is_some()) {
            return Err(ModeError::UnexpectedModule);
        }
        Ok(current.cloned().unwrap_or_else(|| Self {
            id: id.to_owned(),
            options: BTreeMap::new(),
            module: None,
        }))
    }

    /// Find the named deck within the selected mode, independent of menu order.
    pub fn deck<'a>(
        &self,
        decks: &'a [DeckChoice],
        key: &str,
    ) -> Result<&'a DeckChoice, ModeError> {
        unique_deck(
            decks
                .iter()
                .filter(|deck| deck.mode_id == self.id && deck.key == key),
            key,
        )
    }

    pub(crate) fn check_deck(&self, decks: &[DeckChoice], key: &str) -> Result<(), ModeError> {
        if self.id == CONSTRUCTED_MODE && key == RANDOM_DECK {
            return Ok(());
        }
        self.deck(decks, key).map(|_| ())
    }
}

impl StartRequest {
    /// Resolve both request generations against the caller's deck catalog. Legacy requests
    /// with no format use the deck's mode, or Constructed for a random deck.
    pub fn normalized_mode(&self, decks: &[DeckChoice]) -> Result<SelectedMode, ModeError> {
        let implicit = if self.mode.is_none() && self.format.is_none() {
            Some(if self.deck == RANDOM_DECK {
                CONSTRUCTED_MODE
            } else {
                unique_deck(
                    decks.iter().filter(|deck| deck.key == self.deck),
                    &self.deck,
                )?
                .mode_id
            })
        } else {
            None
        };
        let mode =
            SelectedMode::resolve(self.mode.as_ref(), self.format.as_deref(), implicit, decks)?;
        mode.check_deck(decks, &self.deck)?;
        if let Some(deck) = &self.opponent_deck
            && (self.mode.is_some() || mode.id == CONSTRUCTED_MODE)
        {
            mode.check_deck(decks, deck)?;
        }
        Ok(mode)
    }
}
