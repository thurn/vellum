//! Both `XMage` and Forge apply the loss before destroying lethally damaged creatures.
//! Neither offers the choice of destination in the 2017-02-09 Exquisite Archangel ruling.

use vellum_cards::{CARDS, names};
use vellum_engine::{DecisionKind, Zone};
use vellum_scenario::{
    Pick, Slots,
    prelude::{ME, P0, P1, Resolve, Scenario, THEM},
};
use vellum_scenario_types::stack;

const ANGEL: &str = names::EXQUISITE_ARCHANGEL;

fn check(scenario: &Scenario) {
    for slots in Slots::ALL {
        vellum_scenario::trace_with(&CARDS, scenario, slots).unwrap();
    }
    vellum_scenario::plays_alike_in_both_layouts(&CARDS, scenario).unwrap();
    vellum_scenario::plays_alike_with_batches(&CARDS, scenario).unwrap();
}

/// CR 704.3 says to perform the actions "simultaneously as a single event".
/// Neither creature is still present to see the subsequent life gain.
#[test]
fn the_dying_epicure_does_not_trigger_when_its_controller_is_saved() {
    const GAME: Scenario =
        Scenario::new("a creature dying beside the Angel does not see the life gain")
            .interaction(&[names::INFERNO, names::EPICURE_OF_BLOOD])
            .life(P1, 5)
            .battlefield(P1, &[ANGEL, names::EPICURE_OF_BLOOD])
            .battlefield(P0, &[names::MOUNTAIN; 7])
            .hand(P0, &[names::INFERNO])
            .actions(&[
                ME.casts(names::INFERNO),
                Resolve,
                THEM.picks(ANGEL),
                THEM.life(20),
                THEM.has(Zone::Exile, ANGEL, 1),
                THEM.has(Zone::Graveyard, names::EPICURE_OF_BLOOD, 1),
                ME.life(14),
                stack(0),
            ]);
    check(&GAME);
}

/// The ruling says "You choose whether Exquisite Archangel is moved to exile
/// or to your graveyard." Both destinations still give the player life.
#[test]
fn the_angel_can_die_instead_of_going_to_exile() {
    const GAME: Scenario = Scenario::new(
        "a mortally wounded Angel can go to the graveyard and still save its controller",
    )
    .interaction(&[names::INFERNO])
    .life(P1, 5)
    .battlefield(P1, &[ANGEL])
    .battlefield(P0, &[names::MOUNTAIN; 7])
    .hand(P0, &[names::INFERNO])
    .actions(&[
        ME.casts(names::INFERNO),
        Resolve,
        THEM.answers(DecisionKind::ChooseObject, Pick::Done),
        THEM.life(20),
        THEM.has(Zone::Graveyard, ANGEL, 1),
        ME.life(14),
    ]);
    check(&GAME);
}
