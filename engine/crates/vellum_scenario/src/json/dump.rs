//! Scenarios played in Vellum and serialized for oracle replay.

use serde::Serialize;
use vellum_card::CardDef;
use vellum_engine::CardTable;
use vellum_scenario_facts as facts;

use super::ScenarioDef;
use crate::run::with_snapshot;
use crate::{Position, Scenario, trace};

/// Selects the extra facts written by the command-line dump.
#[derive(Clone, Copy, Default)]
pub struct DumpOptions {
    /// Add assertions at priority after a cast, and retain trace mana pools.
    pub checkpoints: bool,
    /// Retain nonempty mana pools before each action for payment replay.
    pub mana_pools: bool,
}

impl DumpOptions {
    /// One scenario as a line of JSON, so exporters can hash and play each line on its own.
    pub fn entry_json(self, table: &'static CardTable, card: &str, scenario: &Scenario) -> String {
        serde_json::to_string(&entry(table, card, scenario, self))
            .expect("scenarios always serialize")
    }
}

/// One scenario as the dump writes it: the card it belongs to, the scenario, and the position
/// each action began from, or why Vellum failed it.
#[derive(Serialize)]
struct Entry<'a> {
    card: &'a str,
    #[serde(flatten, with = "ScenarioDef")]
    scenario: Scenario,
    /// The index of the first of the actions the dump added: the snapshot's assertions.
    #[serde(skip_serializing_if = "Option::is_none")]
    snapshot: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    trace: Option<Vec<Position>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    failure: Option<String>,
    /// What each card the scenario names is, from its definition ([`facts::named`]).
    cards: std::collections::BTreeMap<&'static str, facts::CardFacts>,
}

/// The scenarios of every card, each played on `table`, as a JSON array of `{card, name,
/// setup, actions, snapshot, trace}` objects (`failure` in place of `trace` for a scenario
/// Vellum fails). Each scenario's actions end with public facts from its final position. Named
/// counts omit cards whose zones could differ because each engine makes its own random discard
/// picks.
pub fn to_json(table: &'static CardTable, cards: &[(&str, &[Scenario])]) -> String {
    let entries: Vec<Entry> = cards
        .iter()
        .flat_map(|&(card, scenarios)| {
            scenarios
                .iter()
                .map(move |s| entry(table, card, s, options_with_pools(false)))
        })
        .collect();
    serde_json::to_string_pretty(&entries).expect("scenarios always serialize")
}

/// One scenario of `card`, played on `table`, as one line of JSON with no line break in it,
/// shaped as an element of [`to_json`]'s array, including nonempty trace mana pools.
pub fn entry_json(table: &'static CardTable, card: &str, scenario: &Scenario) -> String {
    dump_entry(table, card, scenario, false)
}

/// One line with nonempty trace mana pools, optionally checking spells at priority after a cast.
pub fn dump_entry(
    table: &'static CardTable,
    card: &str,
    scenario: &Scenario,
    checkpoints: bool,
) -> String {
    options_with_pools(checkpoints).entry_json(table, card, scenario)
}

const fn options_with_pools(checkpoints: bool) -> DumpOptions {
    DumpOptions {
        checkpoints,
        mana_pools: true,
    }
}

fn entry<'a>(
    table: &'static CardTable,
    card: &'a str,
    scenario: &Scenario,
    options: DumpOptions,
) -> Entry<'a> {
    let cards = facts::named(table.cards(), card, scenario);
    let (mut scenario, snapshot) = with_snapshot(table, scenario, options.checkpoints);
    // Says of a game that its cards alone make one for ante that it is.
    scenario.setup.ante = scenario.setup.plays_for_ante()
        || (cards.keys()).any(|name| table.get(name).is_some_and(CardDef::is_only_for_ante));
    let (trace, failure) = match trace(table, &scenario) {
        Ok(mut positions) => {
            if !options.mana_pools && !options.checkpoints {
                for position in &mut positions {
                    position.pools.clear();
                }
            }
            (Some(positions), None)
        }
        Err(e) => (None, Some(e.to_string())),
    };
    Entry {
        card,
        scenario,
        snapshot,
        trace,
        failure,
        cards,
    }
}
