//! Every hand-written scenario names only the cards it may ([`crate::scenario_names`]). A
//! card's own check holds its scenarios to that when it changes; this finds those that another
//! card's change breaks. The landing gate finds them with the `card-scenarios:names` check, which
//! needs no test binary, and full verification runs this too.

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
