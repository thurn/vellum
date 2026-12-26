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

/// The Room payment planner cannot choose creatures to tap. The player can activate
/// the mana ability at priority and spend the resulting mana on the door.
#[test]
fn unlocking_a_door_waits_for_mana_from_tapping_two_creatures() {
    use vellum_card::Colors;
    use vellum_engine::{Opt, Step};
    use vellum_scenario::Live;
    use vellum_scenario::prelude::Permanent;

    const ROOM: &str = names::DOLLMAKERS_SHOP_PORCELAIN_GALLERY;
    const PARENTS: &str = names::SUPPORTIVE_PARENTS;
    const LAND: Permanent = Permanent::new(names::PLAINS);
    let scenario = Scenario::new("the sixth mana for Porcelain Gallery").permanents(
        P0,
        const {
            &[
                Permanent::new(ROOM).doors(true, false),
                Permanent::new(PARENTS),
                Permanent::new(names::GRIZZLY_BEARS),
                LAND,
                LAND,
                LAND,
                LAND,
                LAND,
            ]
        },
    );
    let mut game = Live::new(&CARDS, &scenario).unwrap();
    let activate = ME.activates(PARENTS, 0);
    let Step::Decide(d) = game.position(activate).unwrap() else {
        panic!("expected priority");
    };
    assert!(
        !d.candidates
            .options()
            .any(|o| matches!(o, Opt::Unlock { .. }))
    );
    game.act(activate).unwrap();
    game.act(ME.chooses_color(Colors::WHITE)).unwrap();
    game.act(ME.unlocks(ROOM, names::PORCELAIN_GALLERY))
        .unwrap();
    game.act(ME.tapped(names::PLAINS, 5)).unwrap();
}
