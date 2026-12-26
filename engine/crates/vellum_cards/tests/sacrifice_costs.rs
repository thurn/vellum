use vellum_cards::{CARDS, derive, names};
use vellum_scenario::P0;

#[test]
fn zero_token_fodder_does_not_admit_its_maker() {
    let def = CARDS.get(names::HARDENED_TACTICIAN).unwrap();
    let generated = derive::for_card(def);
    assert!(generated.failures.is_empty(), "{:?}", generated.failures);
    let scenario = generated
        .scenarios
        .iter()
        .find(|scenario| scenario.name.contains("cannot sacrifice 0 fodder"))
        .expect("Hardened Tactician has a zero-token-fodder scenario");
    assert!(
        scenario.interaction.is_empty(),
        "{:?}",
        scenario.interaction
    );
    assert!(
        !scenario.setup.players[P0.index()]
            .library
            .contains(&names::BREEDING_PIT)
    );
    vellum_scenario::run(&CARDS, scenario).unwrap();
}
