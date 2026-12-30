//! The cards that this crate's modules read, which `vellum_cards` supplies as the program runs.
//!
//! A static of this crate cannot name the set crates' tables without depending on them, which
//! would compile the whole crate again for each card file edited. `vellum_cards` calls
//! [`supply`] in each function through which another crate reaches a module that reads the
//! cards.

use std::ops::Deref;
use std::sync::OnceLock;

use vellum_engine::CardTable;
use vellum_scenario::Scenario;

/// The registry's tables and the queries over them.
pub struct Pool {
    pub cards: &'static CardTable,
    pub scenarios: &'static ScenarioTables,
}

static POOL: OnceLock<&'static Pool> = OnceLock::new();

/// Gives this crate the cards. Only the first call counts: a program has one registry.
pub fn supply(pool: &'static Pool) {
    POOL.get_or_init(|| pool);
}

fn pool() -> &'static Pool {
    POOL.get().expect(
        "no cards were supplied: call these modules through `vellum_cards`, which supplies them",
    )
}

/// Stands for `vellum_cards::CARDS`, the table it reads as.
pub struct Cards;

/// Every card Vellum implements.
pub static CARDS: Cards = Cards;

impl Deref for Cards {
    type Target = CardTable;

    fn deref(&self) -> &CardTable {
        pool().cards
    }
}

pub fn scenarios() -> &'static [Written] {
    pool().scenarios.all()
}

pub fn written_scenarios_for(card: &str) -> &'static [Scenario] {
    pool().scenarios.written_for(card)
}

/// A card's name and its hand-written scenarios.
pub type Written = (&'static str, &'static [Scenario]);

/// The set crates' scenario tables. Gathering and searching them is here, so that an edit to a
/// card file compiles neither again in `vellum_cards`.
pub struct ScenarioTables {
    parts: &'static [&'static [Written]],
    gathered: OnceLock<Vec<Written>>,
}

impl ScenarioTables {
    #[must_use]
    pub const fn new(parts: &'static [&'static [Written]]) -> Self {
        ScenarioTables {
            parts,
            gathered: OnceLock::new(),
        }
    }

    /// Every table's entries in order. They are gathered when first asked for. Gathering them
    /// in a static made the compiler read every scenario of every set crate while it checked
    /// `vellum_cards`: 11 of the 14 CPU-seconds of that check at 50,000 cards (the scale
    /// rehearsal, `just scale`).
    pub fn all(&'static self) -> &'static [Written] {
        self.gathered.get_or_init(|| {
            self.parts
                .iter()
                .flat_map(|part| part.iter().copied())
                .collect()
        })
    }

    /// The entry of the card called `card`, or nothing.
    #[must_use]
    pub fn written_for(&self, card: &str) -> &'static [Scenario] {
        self.parts
            .iter()
            .flat_map(|part| part.iter())
            .find_map(|&(name, scenarios)| (name == card).then_some(scenarios))
            .unwrap_or_default()
    }
}
