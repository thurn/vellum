//! The cards that the fixed decklists need, which are all the cards the count benchmarks compile.
//!
//! The champion benchmark plays the decks of `vellum_card_names::decks`, about 200 cards. Every
//! set crate depends on the card vocabulary, which changes in most landings, so a count compiled
//! every card file again to play those. The count build passes `--cfg=deck_cards`
//! (`cargo_count_bench` in `tools/src/vellum_tools/bench.py`), and a set crate's build script
//! then lists only the cards chosen here.
//!
//! A game's table looks cards up by name beyond its decklists: the card a pair melds into and
//! the cards an effect copies by name. The choice therefore follows every card that a chosen
//! card's file or record names. A card missing from it would fail the benchmark when its deck is
//! built, or fail the build when a file reads another's module.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::files::set_crates;
use crate::generate::{camels_used, constant_of_used, constants_used, has_scenarios};
use crate::names::{card_module, set_module};
use crate::store::Store;

/// The files that name the decks' cards, from the repository's root.
pub(crate) const DECKLISTS: [&str; 2] = [
    "engine/crates/vellum_card_names/src/lib.rs",
    "engine/crates/vellum_card_names/src/commander_decks.rs",
];

/// The variable Cargo sets for a build script when the target is built with `--cfg=deck_cards`.
pub(crate) const VARIABLE: &str = "CARGO_CFG_DECK_CARDS";

/// The chosen cards.
pub struct DeckCards {
    /// Each card's name with the path its file has, or would have if it had one.
    cards: BTreeMap<String, PathBuf>,
}

impl DeckCards {
    /// Chooses the cards that the checkout at `root` needs for its decklists.
    ///
    /// # Errors
    ///
    /// When a file cannot be read, or a decklist or a card file names no card of the store.
    pub fn read(root: &Path, store: &Store) -> Result<Self, String> {
        let lists = DECKLISTS
            .iter()
            .map(|file| read(&root.join(file)))
            .collect::<Result<String, String>>()?;
        let sets: BTreeMap<String, PathBuf> = set_crates(&root.join("engine/cards"))
            .into_iter()
            .flat_map(|(_, dir)| std::fs::read_dir(dir).into_iter().flatten())
            .filter_map(|entry| {
                let entry = entry.ok()?;
                Some((entry.file_name().into_string().ok()?, entry.path()))
            })
            .collect();
        let mut waiting: Vec<String> = constants_used(&lists, "names::")
            .into_iter()
            .map(|used| store.by_constant(used).map(str::to_string))
            .collect::<Result<_, String>>()?;
        let mut cards = BTreeMap::new();
        while let Some(name) = waiting.pop() {
            let record = store.card(&name)?;
            if cards.contains_key(&record.name) {
                continue;
            }
            let set = set_module(record.first_set.as_deref().unwrap_or(&record.set));
            // A set with no directory has no card file.
            let dir = (sets.get(&set).cloned()).unwrap_or_else(|| root.join("engine/cards"));
            // A card of several faces may have its file under a face's name, as
            // `eld/brazen_borrower.rs` is of "Brazen Borrower // Petty Theft".
            let faces = record.faces.iter().map(|face| face.name.as_str());
            let paths = std::iter::once(record.name.as_str())
                .chain(faces)
                .map(|name| Ok(dir.join(format!("{}.rs", card_module(name)?))))
                .collect::<Result<Vec<PathBuf>, String>>()?;
            let path = (paths.iter().find(|path| path.is_file()))
                .unwrap_or(&paths[0])
                .clone();
            if path.is_file() {
                let text = read(&path)?;
                waiting.extend(
                    named_by(&text, store).map_err(|e| format!("{}: {e}", path.display()))?,
                );
            }
            waiting.extend(record.meld.map(|meld| meld.into));
            cards.insert(record.name, path);
        }
        Ok(Self { cards })
    }

    /// Whether the card named `name`, by its own name and not a face's, is chosen.
    pub fn has(&self, name: &str) -> bool {
        self.cards.contains_key(name)
    }

    /// Whether the card file at `path`, `<set>/<card>.rs` in any crate, is a chosen card's.
    pub fn has_file(&self, path: &Path) -> bool {
        let place = |path: &Path| {
            let set = path
                .parent()
                .and_then(Path::file_name)
                .map(ToOwned::to_owned);
            (set, path.file_name().map(ToOwned::to_owned))
        };
        let wanted = place(path);
        self.cards.values().any(|chosen| place(chosen) == wanted)
    }

    /// What the choice was read from: the decklists, each chosen card's file, and for a card
    /// without one the directory where a new file would appear.
    pub fn sources(&self, root: &Path) -> Vec<PathBuf> {
        let mut found: Vec<PathBuf> = DECKLISTS.iter().map(|file| root.join(file)).collect();
        found.extend(self.cards.values().map(|path| match path.parent() {
            Some(dir) if !path.is_file() => dir.to_path_buf(),
            _ => path.clone(),
        }));
        found.sort();
        found.dedup();
        found
    }
}

/// The cards that a card file's definition names, leaving out its scenarios, which the count
/// benchmarks do not compile: by constant, or by the module of another file in its crate.
fn named_by(text: &str, store: &Store) -> Result<Vec<String>, String> {
    let definition: String = text
        .lines()
        .take_while(|line| !has_scenarios(line))
        .filter(|line| !line.trim_start().starts_with("//"))
        .flat_map(|line| [line, "\n"])
        .collect();
    let mut found = Vec::new();
    for used in constants_used(&definition, "names::") {
        found.push(store.by_constant(used)?.to_string());
    }
    for used in camels_used(&definition, "Card::") {
        let spelled =
            constant_of_used(used, "Card::", |c| store.by_constant(c).map(str::to_string))?;
        found.push(store.by_constant(&spelled)?.to_string());
    }
    // `crate::<set>::<card>` and `crate::<set>::{<card>, <card>}`. Another path of two modules,
    // such as `crate::tokens::investigate`, is no card's.
    for (at, prefix) in definition.match_indices("crate::") {
        let Some((set, rest)) = definition[at + prefix.len()..].split_once("::") else {
            continue;
        };
        let modules = match rest.strip_prefix('{') {
            Some(list) => list.split('}').next().unwrap_or(list),
            None => rest
                .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
                .next()
                .unwrap_or(rest),
        };
        for module in modules.split(',').map(str::trim) {
            found.extend(store.in_set(set, module).ok().map(str::to_string));
        }
    }
    Ok(found)
}

fn read(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}
