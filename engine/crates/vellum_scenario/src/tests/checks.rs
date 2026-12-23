//! What tells two positions apart when each is checked once.

use super::{CARDS, L};
use vellum_engine::position_key;
use vellum_scenario::{P0, Permanent, Scenario, position};

#[test]
fn positions_share_a_key_only_when_the_state_and_the_cards_are_the_same() {
    const BEAR: &str = "Test Bear";
    const LANDS: Scenario =
        Scenario::new("two lands").permanents(P0, &[Permanent::new(L), Permanent::new(L)]);
    const TAPPED: Scenario = LANDS.permanents(P0, &[Permanent::new(L), Permanent::new(L).tapped()]);
    let key = |scenario: &Scenario| {
        let (t, s) = position(&CARDS, scenario).unwrap();
        position_key(&s, &t)
    };
    assert_eq!(key(&LANDS), key(&LANDS));
    assert_ne!(key(&LANDS), key(&TAPPED));
    assert_ne!(key(&LANDS), key(&LANDS.life(P0, 19)));

    // The same state over a table of other cards is another position.
    let (_, s) = position(&CARDS, &LANDS).unwrap();
    let (lands, _) = position(&CARDS, &LANDS).unwrap();
    let (with_bear, _) = position(&CARDS, &LANDS.hand(P0, &[BEAR])).unwrap();
    assert_ne!(position_key(&s, &lands), position_key(&s, &with_bear));
}
