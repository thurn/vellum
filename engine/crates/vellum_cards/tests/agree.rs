//! `vellum_cards::agree`, which `vellum_scenario same` runs: two card files that write the same
//! ability compare equal, and two that write different ones do not.

use vellum_cards::{CARDS, agree, names};

fn card(name: &str) -> &'static vellum_card::CardDef {
    CARDS.get(name).unwrap_or_else(|| panic!("{name} is built"))
}

#[test]
fn two_cards_that_write_one_ability_are_the_same() {
    let compared =
        agree::compare(card(names::LLANOWAR_ELVES), 0, card(names::FYNDHORN_ELVES)).unwrap();
    assert!(
        compared.same(),
        "{} != {}",
        compared.draft,
        compared.audited
    );
}

#[test]
fn a_different_ability_is_not_the_same() {
    let compared = agree::compare(card(names::LLANOWAR_ELVES), 0, card(names::MOUNTAIN)).unwrap();
    assert!(!compared.same());
}

#[test]
fn a_missing_ability_compares_nothing() {
    assert!(agree::compare(card(names::LLANOWAR_ELVES), 1, card(names::FYNDHORN_ELVES)).is_none());
}
