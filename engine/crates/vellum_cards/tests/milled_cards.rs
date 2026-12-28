//! A card that a cost mills and an ability then refers to.

use vellum_cards::{CARDS, names};
use vellum_scenario::prelude::{ME, ManaColor, P0, P1, Resolve, Scenario, TurnStep, Zone};
use vellum_scenario::run;

/// Progenitus shuffles itself back rather than reaching the graveyard, and a milled card is
/// found only in a public zone (CR 701.17c), so Charmed Pendant adds nothing. This is not one
/// of the card's own scenarios because `XMage` and Forge both add its mana.
#[test]
fn a_milled_card_that_returns_to_the_library_adds_no_mana() {
    let scenario = Scenario::new("Charmed Pendant mills Progenitus")
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[names::CHARMED_PENDANT])
        .hand(P0, &[names::FOREST])
        .library(P0, &[names::PROGENITUS])
        .library(P1, &[names::ISLAND])
        .actions(
            const {
                &[
                    ME.activates(names::CHARMED_PENDANT, 0),
                    Resolve,
                    ME.has(Zone::Library, names::PROGENITUS, 1),
                    ME.mana(ManaColor::White, 0),
                    ME.mana(ManaColor::Green, 0),
                ]
            },
        );
    if let Err(failure) = run(&CARDS, &scenario) {
        panic!("{}: {failure}", scenario.name);
    }
}
