//! An ability that can't be countered, under an effect that also destroys its source.

use vellum_cards::{CARDS, names};
use vellum_scenario::prelude::{ME, P0, P1, Resolve, Scenario, THEM, TurnStep, Zone, stack};
use vellum_scenario::run;

/// Destroying is a separate instruction, so it is still performed when countering is impossible
/// (CR 101.3). This is not one of the card's own scenarios because `XMage` and Forge both keep
/// the artifact.
#[test]
fn an_uncounterable_abilitys_artifact_is_still_destroyed() {
    let scenario = Scenario::new("Ouphe Vandals under Spider-Punk")
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                names::OUPHE_VANDALS,
                names::ROD_OF_RUIN,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
            ],
        )
        .battlefield(P1, &[names::SPIDER_PUNK])
        .library(P0, &[names::FOREST])
        .library(P1, &[names::ISLAND])
        .actions(
            const {
                &[
                    ME.activates(names::ROD_OF_RUIN, 0),
                    ME.targets_player(THEM),
                    ME.activates(names::OUPHE_VANDALS, 0),
                    Resolve,
                    ME.has(Zone::Graveyard, names::ROD_OF_RUIN, 1),
                    stack(1),
                    Resolve,
                    THEM.life(19),
                ]
            },
        );
    if let Err(failure) = run(&CARDS, &scenario) {
        panic!("{}: {failure}", scenario.name);
    }
}
