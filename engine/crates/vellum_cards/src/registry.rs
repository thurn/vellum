//! The generated card and scenario tables and the queries that read them.

use vellum_card::CardDef;
use vellum_engine::CardTable;

// `SET_CARDS`, `SET_SCENARIOS` and `SET_STORE_CARDS`: each set crate's table.
#[cfg(not(lint_only))]
include!(concat!(env!("OUT_DIR"), "/tables.rs"));

/// Clippy's builds compile no set crate for this one (`lint_only` in `Cargo.toml`), so their tables
/// list none. Nothing runs what those builds make.
#[cfg(lint_only)]
const SET_CARDS: &[&[&CardDef]] = &[];
#[cfg(all(lint_only, feature = "scenarios"))]
const SET_SCENARIOS: &[&[(&str, &[vellum_scenario_types::Scenario])]] = &[];
#[cfg(lint_only)]
const SET_STORE_CARDS: &[&[&CardDef]] = &[];

// `shortcuts`, a module per file of `src/shortcuts/`, and `SHORTCUTS`, the table of them.
include!(concat!(env!("OUT_DIR"), "/shortcuts.rs"));

/// Every card Vellum implements: those written in files, which [`CardTable::cards`] lists and
/// tests and sweeps walk, and those complete from the card store, which have no file and which
/// [`CardTable::get`] finds by name (`vellum_card_build`'s `complete`).
pub static CARDS: CardTable =
    CardTable::of_parts_with_shortcuts(SET_CARDS, SET_STORE_CARDS, SHORTCUTS);

/// Every card file's hand-written scenarios (architecture §17.1), by name, in the order of
/// [`CARDS`]. Files without scenarios have an empty slice.
///
/// They are gathered from the set crates' tables when first asked for, as [`CARDS`]' cards
/// are. Gathering them in a static made the compiler read every scenario of every set crate
/// while it checked this crate, on one thread after the set crates had finished: 11 of the 14
/// CPU-seconds of this crate's check at 50,000 cards (the scale rehearsal, `just scale`). Only
/// tests and tools build scenarios, so the app never pays for gathering them.
#[cfg(feature = "scenarios")]
pub fn scenarios() -> &'static [(&'static str, &'static [vellum_scenario::Scenario])] {
    static GATHERED: std::sync::OnceLock<Vec<(&str, &[vellum_scenario::Scenario])>> =
        std::sync::OnceLock::new();
    GATHERED.get_or_init(|| {
        SET_SCENARIOS
            .iter()
            .flat_map(|part| part.iter().copied())
            .collect()
    })
}

/// The written cases of a card selected by a corpus tool, such as `vellum_scenario run --card`.
/// Focused tests declare their own cases or use the rules library.
#[cfg(feature = "scenarios")]
pub fn written_scenarios_for(card: &str) -> &'static [vellum_scenario::Scenario] {
    SET_SCENARIOS
        .iter()
        .flat_map(|part| part.iter())
        .find_map(|&(name, scenarios)| (name == card).then_some(scenarios))
        .unwrap_or_default()
}

/// Every ability, granted ability and casting option of the cards and their tokens, each
/// named for a report and with the address `vellum_engine::coverage` records it by: what a
/// game can exercise (architecture §17.3).
pub fn parts() -> Vec<(String, usize)> {
    let mut defs: Vec<&'static CardDef> = Vec::new();
    for &def in CARDS.cards() {
        for &d in std::iter::once(&def).chain(def.tokens) {
            if !defs.iter().any(|&known| std::ptr::eq(known, d)) {
                defs.push(d);
            }
        }
    }
    defs.into_iter().flat_map(parts_of).collect()
}

/// The parts of [`parts`] that `def` itself has, without its tokens'.
pub fn parts_of(def: &'static CardDef) -> Vec<(String, usize)> {
    use vellum_engine::coverage::address;

    let mut parts = Vec::new();
    for (f, face) in def.faces.iter().enumerate() {
        let name = if f == 0 { def.name } else { face.name };
        for (i, a) in face.abilities.iter().enumerate() {
            // A keyword that lets a card be one of two commanders works before a Commander
            // game begins and in no zone of a game of two (see CR 702.124a), so no game
            // can exercise it: the render tests cover what it says. So does "A deck can have any
            // number of cards named [this]", "up to nine" and "if you're not playing for ante".
            // A commander's chosen color is read in the game, so a game covers that one.
            if (a.commander_keyword_of().is_some() && !a.chooses_commander_color())
                || a.is_about_decks()
            {
                continue;
            }
            parts.push((format!("{name}: ability {i} ({:?})", a.kind()), address(a)));
        }
        for (i, a) in face.grants.iter().enumerate() {
            let what = format!("{name}: granted ability {i} ({:?})", a.kind());
            parts.push((what, address(a)));
        }
        for (i, option) in face.casting.iter().enumerate() {
            let what = format!("{name}: casting option {i} ({option:?})");
            parts.push((what, address(option)));
        }
    }
    parts
}
