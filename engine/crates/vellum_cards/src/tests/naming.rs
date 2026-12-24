//! Every hand-written scenario names only the cards it may ([`crate::scenario_names`]). A
//! card's own check holds its scenarios to that when it changes; this finds those that another
//! card's change breaks. It plays, generates and searches nothing, so the landing gate runs it
//! for every change to a card file or the rules library.

use crate::{library, scenario_names};

#[test]
fn every_hand_written_scenario_names_only_the_cards_it_may() {
    let failures: Vec<String> = crate::scenarios()
        .iter()
        .copied()
        .chain(library::by_card())
        .flat_map(|(name, scenarios)| scenario_names::problems(name, scenarios))
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
