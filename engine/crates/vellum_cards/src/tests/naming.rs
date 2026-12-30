//! Every hand-written scenario names only the cards it may ([`crate::scenario_names`]). A
//! card's own check holds its scenarios to that when it changes; this finds those that another
//! card's change breaks. The landing gate finds them with the `card-scenarios:names` check, which
//! needs no test binary, and full verification runs this too.

use vellum_engine::DecisionKind;
use vellum_scenario::{P0, Pick, Scenario};
use vellum_scenario_types::ME;

use crate::{names, scenario_names};

#[test]
fn every_hand_written_scenario_names_only_the_cards_it_may() {
    let failures = scenario_names::hand_written_problems();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// Both sources of hand-written scenarios are read, the card files' and the rules library's.
#[test]
fn the_hand_written_scenarios_are_the_card_files_and_the_rules_librarys() {
    let read: Vec<_> = scenario_names::hand_written().collect();
    assert!(read.iter().any(|&(name, _)| name == names::LIGHTNING_BOLT));
    let listed = crate::scenarios().len() + crate::library::by_card().count();
    assert_eq!(read.len(), listed);
}

/// Arena is a land and a room of the Undercity: choosing the room names no card, and putting the
/// land on the battlefield does.
#[test]
fn a_dungeons_room_is_not_the_card_with_its_name() {
    const ROOM: Scenario = Scenario::new("chooses the room")
        .actions(&[ME.answers(DecisionKind::Mode, Pick::Named { name: names::ARENA })]);
    const LAND: Scenario = Scenario::new("controls the land").battlefield(P0, &[names::ARENA]);
    let of = |scenario| scenario_names::problems(names::UNDERCITY, [scenario]);
    assert_eq!(of(&ROOM), Vec::<String>::new());
    assert_eq!(of(&LAND).len(), 1);
}

/// Shapeshifter is a card and a creature type: choosing the type names no card, and putting the
/// card on the battlefield does.
#[test]
fn a_creature_type_is_not_the_card_with_its_name() {
    const TYPE: Scenario =
        Scenario::new("chooses the type").actions(&[ME.chooses_named(names::SHAPESHIFTER)]);
    const CARD: Scenario =
        Scenario::new("controls the card").battlefield(P0, &[names::SHAPESHIFTER]);
    let of = |scenario| scenario_names::problems(names::METALLIC_MIMIC, [scenario]);
    assert_eq!(of(&TYPE), Vec::<String>::new());
    assert_eq!(of(&CARD).len(), 1);
}

/// Choosing Desert as a land type needs no other card. Playing the land still does.
#[test]
fn a_land_type_is_not_the_card_with_its_name() {
    const TYPE: Scenario =
        Scenario::new("chooses the type").actions(&[ME.chooses_named(names::DESERT)]);
    const CARD: Scenario = Scenario::new("controls the card").battlefield(P0, &[names::DESERT]);
    let of = |scenario| scenario_names::problems(names::MARCH_FROM_VELIS_VEL, [scenario]);
    assert_eq!(of(&TYPE), Vec::<String>::new());
    assert_eq!(of(&CARD).len(), 1);
}
