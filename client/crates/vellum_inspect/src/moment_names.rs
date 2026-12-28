//! The names of each card's spec moments, kept in the cache under the hash of the program that
//! played them. A card's moment names are known only by playing its scenarios, which takes
//! minutes of CPU over the whole corpus, and they depend on nothing but the program: the cards,
//! their scenarios and the engine are compiled into it. So a later run of the same program reads
//! the names here instead of playing them again.
//!
//! The file holds one line per card: its slug, then each moment's name, separated by tabs.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use crate::{corpus, pack};

/// Each played card's moment names, by the card's slug.
pub type Names = BTreeMap<String, Vec<String>>;

const PREFIX: &str = "corpus-moments-";

/// One program's file in a cache directory.
pub struct Store {
    file: PathBuf,
}

impl Store {
    /// The names played by the program at `program`, kept in `dir`.
    ///
    /// # Errors
    ///
    /// When the program cannot be read.
    pub fn new(dir: &Path, program: &Path) -> Result<Self, String> {
        let (Some(parent), Some(name)) = (program.parent(), program.file_name()) else {
            return Err(format!("{}: not a program's path", program.display()));
        };
        let hash = pack::sources::hash(parent, &[PathBuf::from(name)])?;
        Ok(Self {
            file: dir.join(format!("{PREFIX}{hash}.tsv")),
        })
    }

    /// What this program has played: nothing when the file is missing or unreadable.
    #[must_use]
    pub fn load(&self) -> Names {
        let names = read(&self.file);
        if !names.is_empty() {
            pack::mark_used(&self.file);
        }
        names
    }

    /// What the program that wrote most recently, other than this one, had played.
    #[must_use]
    pub fn previous(&self) -> Option<Names> {
        fs::read_dir(self.file.parent()?)
            .ok()?
            .filter_map(Result::ok)
            .filter(|entry| {
                let name = entry.file_name();
                let name = name.to_string_lossy();
                name.starts_with(PREFIX) && name.ends_with(".tsv") && entry.path() != self.file
            })
            .filter_map(|entry| Some((entry.metadata().ok()?.modified().ok()?, entry.path())))
            .max()
            .map(|(_, path)| read(&path))
    }

    /// Adds `played` to this program's file, replacing it whole. Two programs that write at once
    /// can lose some cards, which are then only played again.
    ///
    /// # Errors
    ///
    /// When the file cannot be written.
    pub fn add(&self, played: Names) -> Result<(), String> {
        let mut names = read(&self.file);
        let before = names.len();
        names.extend(played);
        if names.len() == before {
            return Ok(());
        }
        let text: String = names
            .iter()
            .map(|(slug, moments)| {
                let fields: Vec<&str> = std::iter::once(slug)
                    .chain(moments)
                    .map(String::as_str)
                    .collect();
                format!("{}\n", fields.join("\t"))
            })
            .collect();
        let temporary = self
            .file
            .with_extension(format!("{}.tmp", std::process::id()));
        let fail = |error: std::io::Error| format!("{}: {error}", self.file.display());
        if let Some(dir) = self.file.parent() {
            fs::create_dir_all(dir).map_err(fail)?;
        }
        fs::write(&temporary, text).map_err(fail)?;
        fs::rename(&temporary, &self.file).map_err(fail)
    }
}

fn read(file: &Path) -> Names {
    fs::read_to_string(file)
        .unwrap_or_default()
        .lines()
        .map(|line| {
            let mut fields = line.split('\t').map(str::to_owned);
            (fields.next().unwrap_or_default(), fields.collect())
        })
        .collect()
}

/// The card and moment of a listed name that stands for one moment of one card. A generated name
/// does not: the card's current generated moments stand in for it.
fn card_moment(name: &str) -> Option<(&str, &str)> {
    if corpus::generated_card(name).is_some() {
        return None;
    }
    name.split_once('/')
}

/// The cards with a name in `listed` that `previous` does not have: the ones to play first when
/// looking for a name that no card has.
#[must_use]
pub fn suspects<'a>(listed: &'a BTreeSet<String>, previous: &Names) -> BTreeSet<&'a str> {
    listed
        .iter()
        .filter_map(|name| card_moment(name))
        .filter(|(slug, moment)| {
            !previous
                .get(*slug)
                .is_some_and(|moments| moments.iter().any(|each| each == moment))
        })
        .map(|(slug, _)| slug)
        .collect()
}

/// Whether some name in `listed` certainly names no recording: it is no fixture, and either no
/// card in `cards` has its slug or `known` holds the card's moments and it is none of them.
#[must_use]
pub fn any_missing(
    listed: &BTreeSet<String>,
    fixtures: &BTreeSet<&str>,
    cards: &BTreeSet<&str>,
    known: &Names,
) -> bool {
    listed
        .iter()
        .filter(|name| !fixtures.contains(name.as_str()))
        .filter(|name| corpus::generated_card(name).is_none())
        .any(|name| {
            let Some((slug, moment)) = name.split_once('/') else {
                return true;
            };
            !cards.contains(slug)
                || known
                    .get(slug)
                    .is_some_and(|moments| moments.iter().all(|each| each != moment))
        })
}

#[doc(hidden)]
pub mod internal_tests {
    use super::{BTreeSet, Names, Store, any_missing, fs, suspects};

    fn set(names: &[&str]) -> BTreeSet<String> {
        names.iter().map(|&name| name.to_owned()).collect()
    }

    fn names(slug: &str, moments: &[&str]) -> Names {
        Names::from([(
            slug.to_owned(),
            moments.iter().map(|&each| each.to_owned()).collect(),
        )])
    }

    pub fn a_program_reads_its_own_names_and_suspects_from_anothers() {
        let dir = std::env::temp_dir().join(format!("moment-names-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let store = |program: &str| {
            fs::write(dir.join(program), program).unwrap();
            Store::new(&dir, &dir.join(program)).unwrap()
        };
        let (old, new) = (store("old"), store("new"));
        assert!(new.previous().is_none());
        old.add(names("opt", &["cast"])).unwrap();
        assert_eq!(old.load(), names("opt", &["cast"]));
        assert!(new.load().is_empty());
        let previous = new.previous().unwrap();
        let listed = set(&["opt/cast", "opt/generated-1-x", "ponder/bogus", "fixture"]);
        assert_eq!(suspects(&listed, &previous), BTreeSet::from(["ponder"]));
        fs::remove_dir_all(&dir).unwrap();
    }

    pub fn only_a_certainly_missing_name_counts() {
        let fixtures = BTreeSet::from(["fixture"]);
        let cards = BTreeSet::from(["opt", "ponder"]);
        let known = names("opt", &["cast"]);
        let missing = |name: &str| any_missing(&set(&[name]), &fixtures, &cards, &known);
        assert!(!missing("fixture"));
        assert!(!missing("opt/cast"));
        assert!(!missing("opt/generated-1-x"));
        assert!(!missing("ponder/unplayed"), "ponder is not played yet");
        assert!(missing("opt/bogus"));
        assert!(missing("no-card/cast"));
        assert!(missing("no-fixture"));
    }
}
