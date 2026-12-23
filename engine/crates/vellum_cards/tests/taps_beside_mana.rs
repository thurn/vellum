//! Costs that tap another permanent as well as asking for mana.
//!
//! CR 601.2g has mana abilities activated before costs are paid, so a permanent tapped for the
//! mana can't then be the untapped one the cost taps. `XMage` and Forge offer these abilities
//! anyway, so the positions are played here rather than in the card files.

use vellum_cards::{CARDS, names};
use vellum_scenario::prelude::{ME, P0, Scenario};
use vellum_scenario::run;

/// Plays `scenario`, whose one assertion is that an ability can't be activated. The Island in
/// hand is something to do, so that the player stops at priority.
fn refused(scenario: &Scenario) {
    if let Err(failure) = run(&CARDS, scenario) {
        panic!("{}: {failure}", scenario.name);
    }
}

#[test]
fn an_ability_is_not_offered_when_the_permanent_it_taps_must_make_its_mana() {
    refused(
        &Scenario::new("Heap Gate with one other Gate and no other mana")
            .battlefield(P0, &[names::HEAP_GATE, names::HEAP_GATE])
            .hand(P0, &[names::ISLAND])
            .actions(const { &[ME.can_activate(names::HEAP_GATE, false)] }),
    );
    refused(
        &Scenario::new("Selesnya Evangel with Llanowar Elves and no other mana")
            .battlefield(P0, &[names::SELESNYA_EVANGEL, names::LLANOWAR_ELVES])
            .hand(P0, &[names::ISLAND])
            .actions(const { &[ME.can_activate(names::SELESNYA_EVANGEL, false)] }),
    );
}
