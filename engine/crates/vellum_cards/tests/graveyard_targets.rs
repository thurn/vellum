//! Targeting cards in an opponent's graveyard in a game with a shared graveyard.

use vellum_cards::{CARDS, names};
use vellum_scenario::prelude::{DecisionKind, ME, P0, Resolve, Scenario, Zone};
use vellum_scenario::run;

#[test]
fn only_one_shared_graveyard_card_can_be_targeted_for_an_opponent() {
    const PRIMORDIAL: &str = names::SEPULCHRAL_PRIMORDIAL;
    const BEARS: &str = names::GRIZZLY_BEARS;
    const ELVES: &str = names::LLANOWAR_ELVES;

    const SCENARIO: Scenario =
        Scenario::new("Sepulchral Primordial can take one card from the shared graveyard")
            .hand(P0, &[PRIMORDIAL])
            .battlefield(P0, &[names::SWAMP; 7])
            .shared_graveyard(&[BEARS, ELVES])
            .actions(&[
                ME.casts(PRIMORDIAL),
                Resolve,
                ME.deciding(DecisionKind::TargetCount, 2),
                ME.target_count(1),
                ME.targets(BEARS),
                Resolve,
                ME.picks_up_to(BEARS),
                ME.controls(BEARS, 1),
                ME.has(Zone::Graveyard, ELVES, 1),
            ]);

    run(&CARDS, &SCENARIO).unwrap();
}
