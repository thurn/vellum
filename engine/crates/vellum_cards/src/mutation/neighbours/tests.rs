//! The nodes [`unmutated`] reports, on real cards.

use super::{unmutated, unmutated_except};
use crate::CARDS;

fn card(name: &str) -> &'static vellum_card::CardDef {
    CARDS.get(name).expect("the card has a definition")
}

/// Hypnotic Specter's "that player discards a card at random" names the damaged player, for
/// which the mutation code has no neighbour.
#[test]
fn a_player_with_no_neighbour_is_reported() {
    let found = unmutated(card("Hypnotic Specter"));
    assert!(
        found.contains(&"ability 0: Players::ThatPlayer".to_owned()),
        "{found:?}"
    );
}

/// Each part of Serra Angel, its two keywords, has a neighbour: the keyword dropped.
#[test]
fn a_card_whose_every_node_has_a_neighbour_reports_nothing() {
    assert_eq!(unmutated(card("Serra Angel")), Vec::<String>::new());
}

#[test]
fn a_listed_value_is_left_out() {
    let listed = [("Players::ThatPlayer", "a reason")];
    let found = unmutated_except(card("Hypnotic Specter"), &listed);
    assert!(
        !found
            .iter()
            .any(|line| line.ends_with("Players::ThatPlayer")),
        "{found:?}"
    );
}

/// Dark Ritual's "add {B}{B}{B}" adds mana to you. Its neighbours change the amount, and no
/// code asks for the neighbours of the player, so the walk meets a `Players` the code never
/// recorded.
#[test]
fn a_node_the_code_never_reaches_is_reported_as_unvisited() {
    let found = unmutated(card("Dark Ritual"));
    assert!(
        found.contains(&"unvisited: Players x1".to_owned()),
        "{found:?}"
    );
}
