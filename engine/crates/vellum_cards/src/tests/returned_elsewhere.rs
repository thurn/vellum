//! "Each card returned to your hand this way" of a return that a replacement effect turned into
//! exile ([CR 614.6]): the card was never returned. `XMage` draws for every chosen target and
//! Forge for every card the player owns that moved, so the oracles can't play this.
//!
//! [CR 614.6]: https://yawgatog.com/resources/magic-rules/#R6146

use vellum_engine::Zone;
use vellum_scenario::{P0, Scenario};
use vellum_scenario_types::{ME, Resolve};

use crate::{CARDS, names};

#[test]
fn an_unearthed_creature_exiled_instead_of_returning_draws_no_card() {
    const OUTCOME: &str = names::PARADOXICAL_OUTCOME;
    const ZOMBIE: &str = names::DREGSCAPE_ZOMBIE;
    const RING: &str = names::SOL_RING;
    const SCENARIO: Scenario =
        Scenario::new("Paradoxical Outcome draws nothing for a permanent exiled instead")
            .interaction(&[RING, ZOMBIE])
            .battlefield(
                P0,
                &[
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::SWAMP,
                    RING,
                ],
            )
            .graveyard(P0, &[ZOMBIE])
            .hand(P0, &[OUTCOME])
            .library(P0, &[names::FOREST; 3])
            .actions(&[
                ME.activates(ZOMBIE, 0),
                Resolve,
                ME.casts(OUTCOME),
                ME.target_count(2),
                ME.targets(ZOMBIE),
                Resolve,
                ME.has(Zone::Exile, ZOMBIE, 1),
                ME.has_cards(Zone::Hand, 2),
            ]);
    vellum_scenario::run(&CARDS, &SCENARIO).unwrap_or_else(|e| panic!("{e}"));
}
