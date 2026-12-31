//! The generated card and scenario tables and the queries that read them.

#[cfg(lint_only)]
use vellum_card::CardDef;
#[cfg(feature = "scenarios")]
use vellum_card_checks::pool::ScenarioTables;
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

// `sheets`, a module per file of `src/sheets/`, `SHEETS`, the table of them by number, and
// `SHEET_CARDS`, the definition that holds each one's abilities in a game.
include!(concat!(env!("OUT_DIR"), "/sheets.rs"));

// `ATTRACTIONS`, every printing of an Attraction by number.
include!(concat!(env!("OUT_DIR"), "/attractions.rs"));

/// The rules text of a sticker sheet, or `None` while no file of `src/sheets/` writes it: a
/// sheet with none cannot be played.
pub fn sheet(id: vellum_card::SheetId) -> Option<&'static vellum_card::SheetEntry> {
    SHEETS[usize::from(id.number() - 1)]
}

/// Every card Vellum implements: those written in files, which [`CardTable::cards`] lists and
/// tests and sweeps walk, and those complete from the card store, which have no file and which
/// [`CardTable::get`] finds by name (`vellum_card_build`'s `complete`).
pub static CARDS: CardTable =
    CardTable::of_parts_with_shortcuts(SET_CARDS, SET_STORE_CARDS, SHORTCUTS)
        .with_attractions(ATTRACTIONS)
        .with_sheets(&SHEET_CARDS);

/// Every set crate's scenarios, gathered by `vellum_card_checks`, which a card edit does not
/// compile again.
#[cfg(feature = "scenarios")]
pub(crate) static TABLES: ScenarioTables = ScenarioTables::new(SET_SCENARIOS);

/// Every card file's hand-written scenarios (architecture §17.1), by name, in the order of
/// [`CARDS`]. Files without scenarios have an empty slice. Only tests and tools build scenarios,
/// so the app never pays for gathering them.
#[cfg(feature = "scenarios")]
pub fn scenarios() -> &'static [(&'static str, &'static [vellum_scenario::Scenario])] {
    TABLES.all()
}

/// The written cases of a card selected by a corpus tool, such as `vellum_scenario run --card`.
/// Focused tests declare their own cases or use the rules library.
#[cfg(feature = "scenarios")]
pub fn written_scenarios_for(card: &str) -> &'static [vellum_scenario::Scenario] {
    TABLES.written_for(card)
}

/// The abilities and casting options of every card and its tokens ([`parts_of`]).
pub fn parts() -> Vec<(String, usize)> {
    vellum_engine::coverage::parts(CARDS.cards())
}
