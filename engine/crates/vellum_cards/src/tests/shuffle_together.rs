//! An unearthed permanent whose replacement effect exiles it instead of leaving the battlefield
//! for its owner's library ([CR 614.6], [CR 702.84a]) is not shuffled into its owner's library
//! and does not count toward The Great Aurora's draw count (ruling of June 22, 2015). Both `XMage`
//! (`TheGreatAurora.java`, `apply`, which counts permanents before moving them) and Forge
//! (`ChangeZoneAllEffect.java`, `resolve`, which remembers any card that left its origin zone
//! rather than checking that it reached the library) count the exiled permanent anyway, so no
//! oracle can play this.
//!
//! [CR 614.6]: https://yawgatog.com/resources/magic-rules/#R6146
//! [CR 702.84a]: https://yawgatog.com/resources/magic-rules/#R70284a

use vellum_engine::Zone;
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::ME;

use crate::{CARDS, names};

#[test]
fn shuffle_together_does_not_count_replaced_permanent() {
    const REPLACED: Scenario =
        Scenario::new("The Great Aurora does not count a permanent exiled by a replacement")
            .interaction(&[names::DREGSCAPE_ZOMBIE])
            .battlefield(
                P0,
                &[
                    names::FOREST,
                    names::FOREST,
                    names::FOREST,
                    names::FOREST,
                    names::FOREST,
                    names::FOREST,
                    names::FOREST,
                    names::FOREST,
                    names::FOREST,
                    names::SWAMP,
                ],
            )
            .graveyard(P0, &[names::DREGSCAPE_ZOMBIE])
            .hand(P0, &[names::THE_GREAT_AURORA])
            .library(P0, &[names::FOREST; 2])
            .library(P1, &[names::ISLAND; 2])
            .actions(&[
                ME.activates(names::DREGSCAPE_ZOMBIE, 0),
                ME.casts(names::THE_GREAT_AURORA),
                ME.done_picking(),
                // 10 lands shuffled in; Dregscape Zombie was exiled instead and does not count.
                ME.has_cards(Zone::Hand, 10),
                ME.has_cards(Zone::Library, 2),
                ME.has(Zone::Exile, names::DREGSCAPE_ZOMBIE, 1),
                ME.has(Zone::Exile, names::THE_GREAT_AURORA, 1),
            ]);
    vellum_scenario::run(&CARDS, &REPLACED).unwrap_or_else(|e| panic!("{e}"));
}
