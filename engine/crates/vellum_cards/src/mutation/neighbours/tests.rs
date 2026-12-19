//! The nodes [`unmutated`] reports, on real cards.

use super::{lines, unmutated, unmutated_except};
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

/// Dark Ritual's "add {B}{B}{B}" adds mana to you. Its neighbours change the mana, and no
/// neighbour code asks for the player's, so the player is a node no mutant changes.
#[test]
fn a_node_no_neighbour_code_asks_for_is_reported() {
    let found = unmutated(card("Dark Ritual"));
    assert!(
        found.contains(&"ability 0: Players::You".to_owned()),
        "{found:?}"
    );
}

/// With no site recorded, each node the walk of Dark Ritual meets is one the mutation code
/// never reached.
#[test]
fn a_node_with_no_site_is_reported_as_unvisited() {
    let found = lines(card("Dark Ritual"), &[], &[]);
    assert_eq!(
        found,
        vec![
            "unvisited: Amount x1".to_owned(),
            "unvisited: Players x1".to_owned()
        ]
    );
}

/// The mutation code records a site for every node the walk of a definition meets, so no card
/// file has a node it never reached.
#[test]
fn every_walked_node_of_every_card_has_a_site() {
    let unvisited: Vec<String> = CARDS
        .cards()
        .iter()
        .flat_map(|&def| {
            unmutated(def)
                .into_iter()
                .filter(|line| line.starts_with("unvisited:"))
                .map(move |line| format!("{}: {line}", def.name))
        })
        .collect();
    assert_eq!(unvisited, Vec::<String>::new());
}

/// Unsummon's "return target creature to its owner's hand" names its target, whose neighbour
/// is "this", and the target's filter, whose neighbour is "target artifact".
#[test]
fn a_target_and_its_filter_have_neighbours() {
    let found = unmutated(card("Unsummon"));
    assert!(
        !found
            .iter()
            .any(|line| line.ends_with("Objects::Target") || line.ends_with("Filter::Types")),
        "{found:?}"
    );
}
