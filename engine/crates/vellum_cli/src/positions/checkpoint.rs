//! Per-game checkpoint persistence for resumable position builds.
//!
//! Finished games (including those with zero kept positions) are written atomically to
//! `<out>.resume/games/g<game>.json` outside the final position set directory, alongside a
//! `header.json` whose identity covers the build inputs, deck, settings, code and format.

use std::collections::BTreeMap;
use std::fs;
use std::io::Read as _;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use serde::{Deserialize, Serialize};

use super::{Build, GameCuts, Position, holds_files};
use crate::match_log::files::{self, Lock};

/// Format version for checkpoint headers and per-game records.
pub(super) const CHECKPOINT_FORMAT: u32 = 1;

/// Build identity recorded in `<checkpoint>/header.json` and verified on resume.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct CheckpointHeader {
    format: u32,
    games: u32,
    seed: u64,
    deck: Option<String>,
    settings: String,
    band: [f64; 2],
    turns: [u16; 2],
    score_turns: u16,
    code: String,
}

impl CheckpointHeader {
    fn from_build(b: &Build, turns: [u16; 2], score_turns: u16) -> Result<Self, String> {
        Ok(Self {
            format: CHECKPOINT_FORMAT,
            games: b.games,
            seed: b.seed,
            deck: b.deck.clone(),
            settings: format!("{:?}", b.settings),
            band: b.band,
            turns,
            score_turns,
            code: current_code_id()?,
        })
    }

    /// Names the first field where this checkpoint differs from `expected`, if any.
    fn differs(&self, expected: &Self) -> Option<String> {
        if self.format != expected.format {
            return Some(format!(
                "format is {}, not {}",
                self.format, expected.format
            ));
        }
        if self.games != expected.games {
            return Some(format!("games is {}, not {}", self.games, expected.games));
        }
        if self.seed != expected.seed {
            return Some(format!("seed is {}, not {}", self.seed, expected.seed));
        }
        if self.deck != expected.deck {
            return Some(format!("deck is {:?}, not {:?}", self.deck, expected.deck));
        }
        if self.settings != expected.settings {
            return Some(format!(
                "settings are {}, not {}",
                self.settings, expected.settings
            ));
        }
        if self.band.map(f64::to_bits) != expected.band.map(f64::to_bits) {
            return Some(format!("band is {:?}, not {:?}", self.band, expected.band));
        }
        if self.turns != expected.turns {
            return Some(format!(
                "turns are {:?}, not {:?}",
                self.turns, expected.turns
            ));
        }
        if self.score_turns != expected.score_turns {
            return Some(format!(
                "score_turns is {}, not {}",
                self.score_turns, expected.score_turns
            ));
        }
        if self.code != expected.code {
            return Some("code differs (binary changed since checkpoint was written)".to_owned());
        }
        None
    }
}

/// One finished game's cuts, as saved atomically under `<checkpoint>/games/g<game>.json`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct SavedGame {
    format: u32,
    game: u32,
    cuts: u32,
    clean: u32,
    scored: u32,
    kept: Vec<(String, Position)>,
}

/// The sibling checkpoint directory for final output directory `out` (`<out>.resume`), kept
/// outside the final position set so partial runs never populate `out`.
pub fn checkpoint_dir(out: &Path) -> Result<PathBuf, String> {
    let name = out
        .file_name()
        .ok_or_else(|| format!("{}: cannot derive checkpoint directory", out.display()))?;
    let mut resumed = name.to_os_string();
    resumed.push(".resume");
    Ok(match out.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent.join(resumed),
        _ => PathBuf::from(resumed),
    })
}

/// An open, exclusively locked checkpoint directory and the games already completed in it.
pub(super) struct Checkpoint {
    dir: PathBuf,
    lock: Lock,
    pub(super) completed: BTreeMap<u32, GameCuts>,
}

impl Checkpoint {
    /// Opens or creates `dir` for build `b`. When `resume` is false, refuses an existing
    /// non-empty checkpoint directory so resume is always explicit.
    pub(super) fn open(
        dir: &Path,
        b: &Build,
        turns: [u16; 2],
        score_turns: u16,
        resume: bool,
    ) -> Result<Self, String> {
        let expected = CheckpointHeader::from_build(b, turns, score_turns)?;
        let has_files = holds_files(dir);
        if !resume && has_files {
            return Err(format!(
                "{} already holds a checkpoint: pass --resume to continue or remove it",
                dir.display()
            ));
        }
        if !has_files {
            return Self::create_fresh(dir, &expected);
        }
        Self::open_existing(dir, &expected)
    }

    fn create_fresh(dir: &Path, header: &CheckpointHeader) -> Result<Self, String> {
        let games_dir = dir.join("games");
        fs::create_dir_all(&games_dir).map_err(|e| format!("{}: {e}", games_dir.display()))?;
        let lock = files::lock(dir)?;
        let header_path = dir.join("header.json");
        if header_path.exists() || holds_files(&games_dir) {
            return Err(format!(
                "{} already holds a checkpoint: pass --resume to continue or remove it",
                dir.display()
            ));
        }
        let json = serde_json::to_string_pretty(header).map_err(|e| e.to_string())? + "\n";
        files::write_whole(&header_path, json.as_bytes())?;
        Ok(Self {
            dir: dir.to_owned(),
            lock,
            completed: BTreeMap::new(),
        })
    }

    fn open_existing(dir: &Path, expected: &CheckpointHeader) -> Result<Self, String> {
        let at = |e: &dyn std::fmt::Display| format!("{}: {e}", dir.display());
        let lock = files::lock(dir)?;
        let header_path = dir.join("header.json");
        let text = match fs::read_to_string(&header_path) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                return Err(at(
                    &"holds files but no header.json: pass another --out or remove it",
                ));
            }
            Err(e) => return Err(format!("{}: {e}", header_path.display())),
        };
        let held: CheckpointHeader = serde_json::from_str(&text)
            .map_err(|e| format!("{}: corrupt checkpoint header: {e}", header_path.display()))?;
        if let Some(reason) = held.differs(expected) {
            return Err(at(&format!(
                "checkpoint does not match this build ({reason}): pass another --out or remove it"
            )));
        }
        validate_top_entries(dir)?;
        let games_dir = dir.join("games");
        if !games_dir.is_dir() {
            return Err(at(&"corrupt checkpoint: missing games directory"));
        }
        let completed = load_games(&games_dir, expected.games)?;
        Ok(Self {
            dir: dir.to_owned(),
            lock,
            completed,
        })
    }

    /// Saves one finished game atomically under `<checkpoint>/games/g<game>.json`.
    pub(super) fn save_game(&self, game: u32, cuts: &GameCuts) -> Result<(), String> {
        let saved = SavedGame {
            format: CHECKPOINT_FORMAT,
            game,
            cuts: cuts.cuts,
            clean: cuts.clean,
            scored: cuts.scored,
            kept: cuts.kept.clone(),
        };
        let json = serde_json::to_string_pretty(&saved).map_err(|e| e.to_string())? + "\n";
        let path = self.dir.join("games").join(format!("g{game:04}.json"));
        files::write_whole(&path, json.as_bytes())
    }

    /// Releases the lock and removes the checkpoint directory once the final set is written.
    pub(super) fn finish(self) -> Result<(), String> {
        let dir = self.dir;
        drop(self.lock);
        fs::remove_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))
    }
}

/// Refuses unexpected files or directories at the top level of `dir` so an unrelated directory
/// is never mistaken for a checkpoint.
fn validate_top_entries(dir: &Path) -> Result<(), String> {
    let entries = fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    for entry in entries {
        let entry = entry.map_err(|e| format!("{}: {e}", dir.display()))?;
        let name = entry.file_name();
        let Some(name) = name.to_str() else {
            return Err(format!(
                "{}: unexpected entry in checkpoint directory",
                entry.path().display()
            ));
        };
        match name {
            "header.json" | "games" | "lock" | "lock.guard" => {}
            "header.tmp" => {
                let _ = fs::remove_file(entry.path());
            }
            _ => {
                return Err(format!(
                    "{}: unexpected entry {name:?} in checkpoint directory",
                    dir.display()
                ));
            }
        }
    }
    Ok(())
}

/// Loads and validates every completed game file in `games_dir`, cleaning up any `.tmp` files
/// left by an interrupted atomic write.
fn load_games(games_dir: &Path, total_games: u32) -> Result<BTreeMap<u32, GameCuts>, String> {
    let entries = fs::read_dir(games_dir).map_err(|e| format!("{}: {e}", games_dir.display()))?;
    let mut completed = BTreeMap::new();
    for entry in entries {
        let entry = entry.map_err(|e| format!("{}: {e}", games_dir.display()))?;
        let path = entry.path();
        if path.is_dir() {
            return Err(format!(
                "{}: unexpected directory in checkpoint games",
                path.display()
            ));
        }
        let name = entry.file_name();
        let Some(name) = name.to_str() else {
            return Err(format!(
                "{}: unexpected file in checkpoint games",
                path.display()
            ));
        };
        if parse_game_filename(name, ".tmp").is_some() {
            let _ = fs::remove_file(&path);
            continue;
        }
        let Some(file_game) = parse_game_filename(name, ".json") else {
            return Err(format!(
                "{}: unexpected file {name:?} in checkpoint games",
                games_dir.display()
            ));
        };
        let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let saved: SavedGame = serde_json::from_str(&text)
            .map_err(|e| format!("{}: corrupt game checkpoint: {e}", path.display()))?;
        if saved.format != CHECKPOINT_FORMAT {
            return Err(format!(
                "{}: checkpoint format is {}, not {CHECKPOINT_FORMAT}",
                path.display(),
                saved.format
            ));
        }
        if saved.game != file_game {
            return Err(format!(
                "{}: corrupt game checkpoint: record is for game {}, not {file_game}",
                path.display(),
                saved.game
            ));
        }
        if saved.game >= total_games {
            return Err(format!(
                "{}: corrupt game checkpoint: game {} is out of range for {total_games} games",
                path.display(),
                saved.game
            ));
        }
        for (pos_name, pos) in &saved.kept {
            let expected_name = format!("g{:04}-t{}.json", saved.game, pos.turn);
            if pos_name != &expected_name {
                return Err(format!(
                    "{}: corrupt game checkpoint: position {pos_name:?} should be {expected_name:?}",
                    path.display()
                ));
            }
        }
        if completed
            .insert(
                saved.game,
                GameCuts {
                    cuts: saved.cuts,
                    clean: saved.clean,
                    scored: saved.scored,
                    kept: saved.kept,
                },
            )
            .is_some()
        {
            return Err(format!(
                "{}: duplicate checkpoint for game {}",
                games_dir.display(),
                saved.game
            ));
        }
    }
    Ok(completed)
}

/// Parses `g<digits><suffix>` into its game number.
fn parse_game_filename(name: &str, suffix: &str) -> Option<u32> {
    let digits = name.strip_prefix('g')?.strip_suffix(suffix)?;
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok()
}

/// A stable digest of the running binary, cached once per process, so resuming after any code
/// or deck rebuild is refused instead of mixing results from two builds.
fn current_code_id() -> Result<String, String> {
    static ID: OnceLock<Result<String, String>> = OnceLock::new();
    ID.get_or_init(|| {
        let exe = std::env::current_exe().map_err(|e| format!("finding this binary: {e}"))?;
        hash_file(&exe)
    })
    .clone()
}

/// Hashes `path`'s length and bytes into a 128-bit hex digest using 8-byte words.
fn hash_file(path: &Path) -> Result<String, String> {
    let mut file = fs::File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    let mut buf = vec![0u8; 65_536];
    let mut h1: u64 = 0xcbf2_9ce4_8422_2325;
    let mut h2: u64 = 0x8422_2325_cbf2_9ce4;
    let mut len: u64 = 0;
    loop {
        let n = file
            .read(&mut buf)
            .map_err(|e| format!("{}: {e}", path.display()))?;
        if n == 0 {
            break;
        }
        len = len.wrapping_add(n as u64);
        let (chunks, rem) = buf[..n].as_chunks::<8>();
        for chunk in chunks {
            let word = u64::from_le_bytes(*chunk);
            h1 = (h1 ^ word).wrapping_mul(0x0100_0000_01b3);
            h2 = (h2.rotate_left(13) ^ word).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        }
        for &b in rem {
            h1 = (h1 ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
            h2 = (h2.rotate_left(7) ^ u64::from(b)).wrapping_mul(0x9e37_79b9_7f4a_7c15);
        }
    }
    Ok(format!("{len:016x}-{h1:016x}-{h2:016x}"))
}
