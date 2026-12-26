//! An Equipment's ability that sacrifices the equipped creature, where another player controls it.

use vellum_cards::{CARDS, names};
use vellum_scenario::prelude::{ME, P0, Resolve, Scenario, THEM, TurnStep, advance_to, stack};
use vellum_scenario::run;

/// Thirsting Axe's controller gives the equipped creature to the other player. The ability still
/// triggers, and sacrifices nothing (see CR 701.21a): "A player can't sacrifice something that
/// isn't a permanent, or something that's a permanent they don't control."
///
/// Forge sacrifices the creature whoever controls it, and `XMage` never triggers for a creature that
/// dealt no damage, so this lives as a native integration test rather than an oracle-checked library
/// scenario.
#[test]
fn an_equipment_does_not_sacrifice_another_players_creature() {
    const SCENARIO: Scenario =
        Scenario::new("Thirsting Axe can't take a creature that another player controls")
            .interaction(&[
                names::THIRSTING_AXE,
                names::HARMLESS_OFFERING,
                names::HILL_GIANT,
            ])
            .battlefield(
                P0,
                &[
                    names::THIRSTING_AXE,
                    names::HILL_GIANT,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                ],
            )
            .hand(P0, &[names::HARMLESS_OFFERING])
            .actions(&[
                ME.activates(names::THIRSTING_AXE, 2),
                Resolve,
                ME.casts(names::HARMLESS_OFFERING),
                ME.targets(names::HILL_GIANT),
                Resolve,
                THEM.pt(names::HILL_GIANT, 7, 3),
                advance_to(1, TurnStep::End),
                stack(1),
                Resolve,
                THEM.controls(names::HILL_GIANT, 1),
            ]);
    if let Err(failure) = run(&CARDS, &SCENARIO) {
        panic!("{}: {failure}", SCENARIO.name);
    }
}
