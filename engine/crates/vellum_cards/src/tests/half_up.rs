//! When the lands that "sacrifice half the lands you control, rounded up" halves are counted
//! ([`vellum_card::Measure::HalfUp`]): as the total cost is determined ([CR 601.2f]): "Then the
//! resulting total cost becomes “locked in.” If effects would change the total cost after this
//! time, they have no effect." Mana abilities are activated after that (see CR 601.2g).
//!
//! `XMage` and Forge both pay the mana first and count the lands only when they reach the sacrifice,
//! so they take one Forest fewer here. That is why this scenario is not among those of the rules
//! library, which the oracles play: neither can confirm it.
//!
//! [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f

use vellum_engine::Zone;
use vellum_scenario::{P0, Scenario};
use vellum_scenario_types::ME;

use crate::{CARDS, names};

/// Five lands make the half three. Crystal Vein then sacrifices itself for {C}{C}, and three of the
/// four Forests left are still owed.
#[test]
fn a_land_sacrificed_for_mana_counts_toward_the_half_and_does_not_pay_it() {
    const VEIN: &str = names::CRYSTAL_VEIN;
    const FOREST: &str = names::FOREST;
    const SPLIT: &str = names::TECTONIC_SPLIT;
    const CAST: Scenario = Scenario::new("the half is counted before the mana is made")
        .interaction(&[VEIN])
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST, VEIN])
        .hand(P0, &[SPLIT])
        .actions(&[
            ME.casts(SPLIT),
            ME.has(Zone::Graveyard, VEIN, 1),
            ME.has(Zone::Graveyard, FOREST, 3),
            ME.controls(FOREST, 1),
        ]);
    vellum_scenario::run(&CARDS, &CAST).unwrap();
}
