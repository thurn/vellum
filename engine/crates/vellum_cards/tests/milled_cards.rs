//! A milled card that a cost or an effect then refers to.

use vellum_cards::{CARDS, names};
use vellum_scenario::prelude::{
    ME, ManaColor, P0, P1, Resolve, Scenario, THEM, TurnStep, Zone, advance_to,
};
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

/// Rest in Peace exiles the milled cards, and Shadow Kin's "exile a creature card from among"
/// them still exiles one (CR 406.7), so "if you do" holds. This is not one of the card's own
/// scenarios because `XMage` and Forge both offer only milled cards in a graveyard.
#[test]
fn a_milled_card_already_in_exile_can_be_exiled_again() {
    let scenario = Scenario::new("Shadow Kin becomes a milled creature that Rest in Peace exiled")
        .battlefield(P0, &[names::SHADOW_KIN, names::REST_IN_PEACE])
        .library(P0, &[names::ISLAND; 8])
        .library(
            P1,
            &[
                names::ISLAND,
                names::ISLAND,
                names::HILL_GIANT,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .actions(
            const {
                &[
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.done_attacking(),
                    advance_to(3, TurnStep::Upkeep),
                    Resolve,
                    ME.yes(),
                    THEM.has(Zone::Exile, names::HILL_GIANT, 1),
                    ME.controls(names::HILL_GIANT, 1),
                    ME.controls(names::SHADOW_KIN, 0),
                ]
            },
        );
    if let Err(failure) = run(&CARDS, &scenario) {
        panic!("{}: {failure}", scenario.name);
    }
}
