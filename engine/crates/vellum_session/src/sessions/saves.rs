//! Listing saved games in the replay folder ([`Sessions::saves`] and [`list_saves`]), with
//! each save's latest recorded turn, decision count, edited flag and on-disk rolling generations.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::Deserialize;

use super::Sessions;
use super::resume::timestamp_key;
use crate::writer::split_generation;

/// Summary of one saved game in the replay folder, returned by [`Sessions::saves`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SaveInfo {
    /// The save's identifier (the primary file's stem, without `.json`).
    pub name: String,
    /// The primary save path (`<dir>/<name>.json`), even if only older generations exist on disk.
    pub path: PathBuf,
    /// The latest turn number recorded in a checkpoint of the newest readable generation, or
    /// `None` if no generation is readable or the game has not reached its first turn checkpoint.
    pub turn: Option<u16>,
    /// How many entries the newest readable generation's choice log holds, or `None` if no
    /// generation parses.
    pub decisions: Option<usize>,
    /// Whether the newest readable generation is marked edited.
    pub edited: bool,
    /// The rolling generations present on disk for this save, newest first (`0` for `.json`,
    /// `1` for `.1.json`, `2` for `.2.json`).
    pub generations: Vec<SaveGeneration>,
}

/// One on-disk rolling generation of a saved game.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SaveGeneration {
    /// Generation index: `0` for `<name>.json`, `1` for `<name>.1.json`, `2` for `<name>.2.json`.
    pub index: usize,
    /// Full path to this generation file.
    pub path: PathBuf,
}

/// Minimal subset of a replay JSON file read when listing saves, so `saves` does not replay
/// games or fail on newer log entry variants.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SaveHeader {
    #[serde(default)]
    edited: bool,
    #[serde(default)]
    from: Option<CheckpointTurn>,
    #[serde(default)]
    log: Vec<LogEntryTurn>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CheckpointTurn {
    turn: u16,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum LogEntryTurn {
    Checkpoint { checkpoint: CheckpointTurn },
    Other(serde::de::IgnoredAny),
}

impl Sessions {
    /// Lists every saved game in the replay folder, newest first, with its latest recorded turn,
    /// decision count, edited flag and on-disk rolling generations. Returns an empty list when
    /// no replay folder is configured.
    pub fn saves(&self) -> Vec<SaveInfo> {
        let Some(dir) = self.replays.as_deref() else {
            return Vec::new();
        };
        list_saves(dir)
    }
}

/// Lists every saved game in `dir`, newest first by timestamp prefix (with any non-timestamped
/// `.json` files afterwards in name order), grouping rolling generations (`.json`, `.1.json`,
/// `.2.json`) under their primary save.
pub fn list_saves(dir: &Path) -> Vec<SaveInfo> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut grouped: BTreeMap<PathBuf, Vec<SaveGeneration>> = BTreeMap::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Some((base, index)) = split_generation(&path) else {
            continue;
        };
        grouped
            .entry(base)
            .or_default()
            .push(SaveGeneration { index, path });
    }

    let records = super::matches::Records::read(dir);
    grouped.retain(|path, _| !records.previous.contains_key(path));
    for (path, record) in records.active {
        if record.over() {
            grouped.remove(&path);
        } else {
            grouped.entry(path).or_default();
        }
    }
    let mut saves: Vec<(Option<(u64, u32)>, SaveInfo)> = grouped
        .into_iter()
        .map(|(path, mut generations)| {
            generations.sort_unstable_by_key(|generation| generation.index);
            let name = path
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            let summary = generations
                .iter()
                .find_map(|generation| read_summary(&generation.path));
            let (turn, decisions, edited) = match summary {
                Some((turn, decisions, edited)) => (turn, Some(decisions), edited),
                None => (None, None, false),
            };
            let key = timestamp_key(&path);
            (
                key,
                SaveInfo {
                    name,
                    path,
                    turn,
                    decisions,
                    edited,
                    generations,
                },
            )
        })
        .collect();

    saves.sort_unstable_by(|(a_key, a_info), (b_key, b_info)| {
        b_key.cmp(a_key).then_with(|| a_info.name.cmp(&b_info.name))
    });
    saves.into_iter().map(|(_, info)| info).collect()
}

/// Reads `(turn, decisions, edited)` from a replay JSON file without replaying it.
fn read_summary(path: &Path) -> Option<(Option<u16>, usize, bool)> {
    let bytes = std::fs::read(path).ok()?;
    let header: SaveHeader = crate::json::from_bytes(&bytes).ok()?;
    let turn = header
        .log
        .iter()
        .rev()
        .find_map(|entry| match entry {
            LogEntryTurn::Checkpoint { checkpoint } => Some(checkpoint.turn),
            LogEntryTurn::Other(_) => None,
        })
        .or_else(|| header.from.map(|from| from.turn));
    Some((turn, header.log.len(), header.edited))
}
