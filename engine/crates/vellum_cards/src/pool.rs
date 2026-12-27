//! The cards that this crate's modules read, which `vellum_cards` supplies as the program runs.
//!
//! A static of this crate cannot name the set crates' tables without depending on them, which
//! would compile the whole crate again for each card file edited. `vellum_cards` calls
//! [`supply`] in each function through which another crate reaches a module that reads the
//! cards.

use std::ops::Deref;
use std::sync::OnceLock;

use vellum_card::CardDef;
use vellum_engine::CardTable;
use vellum_scenario::Scenario;

/// The registry's tables and the queries over them.
pub struct Pool {
    pub cards: &'static CardTable,
    pub scenarios: fn() -> &'static [(&'static str, &'static [Scenario])],
    pub written_scenarios_for: fn(&str) -> &'static [Scenario],
    pub parts_of: fn(&'static CardDef) -> Vec<(String, usize)>,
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

/// Every card file's hand-written scenarios, by name.
pub fn scenarios() -> &'static [(&'static str, &'static [Scenario])] {
    (pool().scenarios)()
}

/// The hand-written scenarios of the card named `card`.
pub fn written_scenarios_for(card: &str) -> &'static [Scenario] {
    (pool().written_scenarios_for)(card)
}

/// What a game can exercise of `def`, each part named and with its coverage address.
pub fn parts_of(def: &'static CardDef) -> Vec<(String, usize)> {
    (pool().parts_of)(def)
}
