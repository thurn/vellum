//! The modules of `vellum_card_checks` that read the cards, as other crates call them: each
//! function gives that crate the registry before it runs.
//!
//! Export a new function of those modules here too, and call [`supplied`] in it if it reads the
//! cards. One that is called without them panics and says so.

use vellum_card_checks::pool::{Pool, supply};

/// Gives `vellum_card_checks` the cards of [`crate::CARDS`].
fn supplied() {
    static POOL: Pool = Pool {
        cards: &crate::CARDS,
        scenarios: crate::scenarios,
        written_scenarios_for: crate::written_scenarios_for,
        parts_of: crate::parts_of,
    };
    supply(&POOL);
}

/// Runs `vellum_scenario` with this registry available to every command.
pub fn scenario_command() -> std::process::ExitCode {
    supplied();
    vellum_card_checks::scenario_command()
}

/// Fixed decklists and decks dealt from this registry.
pub mod decks {
    use vellum_card_checks::decks;
    use vellum_engine::card::CardDef;

    pub use vellum_card_checks::decks::{
        DEADGUY_ALE, DEADGUY_ALE_SIDEBOARD, DIMIR_HOGAAK, DIMIR_HOGAAK_SIDEBOARD, FORGETFUL_FISH,
        FUZZ_NONBASICS, KEYSTONE_FAMILIES, LEGACY_JESKAI_CONTROL, LEGACY_JESKAI_CONTROL_SIDEBOARD,
        LEGACY_OMNI_ALUREN, LEGACY_OMNI_ALUREN_SIDEBOARD, NamedDeck, TEST_DECKS, fuzz_deck_from,
        named, owned, rank, shared_deck, test_deck, test_pairing, test_pairing_keys,
    };

    /// The named keystone family with every basic land.
    #[must_use]
    pub fn keystone_family(name: &str) -> Option<Vec<&'static CardDef>> {
        super::supplied();
        decks::keystone_family(name)
    }

    /// Every keystone family together with the basic lands.
    #[must_use]
    pub fn keystone_pool() -> Vec<&'static CardDef> {
        super::supplied();
        decks::keystone_pool()
    }

    /// A deck dealt from the keystone pool.
    #[must_use]
    pub fn pool_deck(seed: u64) -> Vec<(u8, &'static str)> {
        super::supplied();
        decks::pool_deck(seed)
    }

    /// A deck dealt from all implemented card files.
    #[must_use]
    pub fn fuzz_deck(seed: u64) -> Vec<(u8, &'static str)> {
        super::supplied();
        decks::fuzz_deck(seed)
    }
}

/// The scenarios generated from a card's definition.
pub mod derive {
    use vellum_card_checks::derive;
    use vellum_engine::CardTable;
    use vellum_engine::card::CardDef;
    use vellum_scenario::Scenario;

    pub use derive::{Generated, PREFIX, Planned, digest, has_custom_body, malformed};

    /// [`derive::custom`].
    pub fn custom() -> Vec<&'static str> {
        super::supplied();
        derive::custom()
    }

    /// [`derive::of_card`].
    pub fn of_card(def: &'static CardDef) -> &'static [Scenario] {
        super::supplied();
        derive::of_card(def)
    }

    /// [`derive::for_card`].
    pub fn for_card(def: &'static CardDef) -> Generated {
        super::supplied();
        derive::for_card(def)
    }

    /// [`derive::for_card_with`].
    pub fn for_card_with(cards: &'static CardTable, def: &'static CardDef) -> Generated {
        super::supplied();
        derive::for_card_with(cards, def)
    }

    /// [`derive::plan`].
    pub fn plan(def: &'static CardDef) -> Option<Planned> {
        super::supplied();
        derive::plan(def)
    }

    /// [`derive::plan_with`].
    pub fn plan_with(cards: &'static CardTable, def: &'static CardDef) -> Option<Planned> {
        super::supplied();
        derive::plan_with(cards, def)
    }

    /// [`derive::unplanned`].
    pub fn unplanned(def: &'static CardDef, scenarios: &[Scenario]) -> Vec<String> {
        super::supplied();
        derive::unplanned(def, scenarios)
    }
}

/// Short scenarios projected from random pool games.
pub mod windows {
    use vellum_card_checks::windows;
    pub use windows::{Check, PoolPosition, project};

    /// Try a window at each of `count` consecutive seeds.
    pub fn scenarios(count: usize, seed: u64) -> Vec<vellum_scenario::Scenario> {
        super::supplied();
        windows::scenarios(count, seed)
    }

    /// Play the same pool game as the generator, checking each step for exhaustive search.
    pub fn pool_position(seed: u64, check: Check) -> Result<Option<PoolPosition>, String> {
        super::supplied();
        windows::pool_position(seed, Some(check))
    }
}

/// The scenarios generated from a seed.
pub mod generate {
    use vellum_card_checks::generate;
    use vellum_scenario::Scenario;

    pub use generate::CARD;

    /// [`generate::scenarios`].
    pub fn scenarios(count: usize, seed: u64) -> Vec<Scenario> {
        super::supplied();
        generate::scenarios(count, seed)
    }

    /// [`generate::seeded`].
    pub fn seeded(first: u64) -> impl Iterator<Item = (u64, Option<Scenario>)> {
        super::supplied();
        generate::seeded(first)
    }
}

/// Scenarios that pair a card with a face whose characteristics it tests.
pub mod pairs {
    /// Tries each seed once, starting at `seed`.
    pub fn scenarios(count: usize, seed: u64) -> Vec<vellum_scenario::Scenario> {
        super::supplied();
        vellum_card_checks::pairs::scenarios(count, seed)
    }
}

/// The check that a card's scenarios tell its definition from each neighbour of it.
pub mod mutation {
    use vellum_card_checks::mutation;
    use vellum_engine::card::CardDef;
    use vellum_scenario::Scenario;

    use crate::crew::Crew;

    pub use mutation::{EQUIVALENT, ORACLE_BLIND, Report};

    /// [`mutation::generated`].
    pub fn generated(def: &'static CardDef, scenarios: &[Scenario], crew: &Crew) -> Report {
        super::supplied();
        mutation::generated(def, scenarios, crew)
    }

    /// [`mutation::witnesses`].
    pub fn witnesses(def: &'static CardDef) -> Vec<&'static str> {
        super::supplied();
        mutation::witnesses(def)
    }

    /// [`mutation::witnesses_among`].
    pub fn witnesses_among(def: &'static CardDef, generated: &[Scenario]) -> Vec<&'static str> {
        super::supplied();
        mutation::witnesses_among(def, generated)
    }
}

/// One card file's check.
pub mod card_check {
    use vellum_card_checks::card_check;
    use vellum_engine::card::CardDef;
    use vellum_scenario::Scenario;

    use crate::crew::Crew;

    pub use card_check::{DEFINITIONS, Findings, LIBRARY, NAMES};

    /// [`card_check::library`].
    pub fn library() -> Vec<String> {
        super::supplied();
        card_check::library()
    }

    /// [`card_check::definitions`].
    pub fn definitions() -> Vec<String> {
        super::supplied();
        card_check::definitions()
    }

    /// [`card_check::check`].
    pub fn check(def: &'static CardDef, crew: &Crew) -> Findings {
        super::supplied();
        card_check::check(def, crew)
    }

    /// [`card_check::layout_failure`].
    pub fn layout_failure(card: &str, scenario: &Scenario) -> Option<String> {
        super::supplied();
        card_check::layout_failure(card, scenario)
    }

    /// [`card_check::plays_alike_in_every_slot_order`].
    pub fn plays_alike_in_every_slot_order(card: &str, scenario: &Scenario) -> Option<String> {
        super::supplied();
        card_check::plays_alike_in_every_slot_order(card, scenario)
    }
}

/// Which cards a scenario may name.
pub mod scenario_names {
    use vellum_card_checks::scenario_names;
    use vellum_scenario::Scenario;

    /// [`scenario_names::hand_written_problems`].
    pub fn hand_written_problems() -> Vec<String> {
        super::supplied();
        scenario_names::hand_written_problems()
    }

    /// [`scenario_names::problems`].
    pub fn problems<'a>(
        name: &str,
        scenarios: impl IntoIterator<Item = &'a Scenario>,
    ) -> Vec<String> {
        super::supplied();
        scenario_names::problems(name, scenarios)
    }
}
