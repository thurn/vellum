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

#[test]
fn a_self_entry_has_no_player_to_change() {
    let def = card("Nest Invader");
    assert!(
        !unmutated(def)
            .iter()
            .any(|line| line.ends_with("Players::EachPlayer"))
    );
    assert!(
        !super::mutants(def)
            .iter()
            .any(|m| m.kind == super::Kind::TriggerPlayer)
    );
}

/// Knowledge Pool's entry has two occurrences of `EachPlayer`. Its instruction still
/// needs a neighbour for the player whose library supplies the exiled cards.
#[test]
fn an_entry_placeholder_does_not_cover_the_same_player_in_its_effect() {
    let found = unmutated(card("Knowledge Pool"));
    assert!(
        found.contains(&"ability 0: Players::EachPlayer".to_owned()),
        "{found:?}"
    );
}

/// Copper Tablet's upkeep has no object. Changing its subject to "this" fails listener
/// validation. Changing whose upkeep it is leaves "that player" in the damage instruction.
#[test]
fn the_upkeep_player_covers_neither_the_subject_nor_the_damage_recipient() {
    let def = card("Copper Tablet");
    let found = unmutated(def);
    assert!(
        found.iter().any(|line| line.ends_with("Subject::A")),
        "{found:?}"
    );
    assert!(
        found
            .iter()
            .any(|line| line.ends_with("Players::ThatPlayer")),
        "{found:?}"
    );
    assert!(
        !found
            .iter()
            .any(|line| line.ends_with("Players::EachPlayer")),
        "{found:?}"
    );
}

/// The caster changes independently of the spell filter and the count of spells cast.
#[test]
fn a_cast_player_mutant_keeps_the_second_spell_of_that_caster() {
    use vellum_card::{CastNumber, Filter, Players, Subject, TriggerEvent};
    let def = card("Ledger Shredder");
    let changed = super::mutants(def)
        .into_iter()
        .find(|m| m.kind == super::Kind::TriggerPlayer)
        .unwrap();
    let trigger = changed.def.front().abilities[0].trigger().unwrap();
    assert!(matches!(trigger.event, TriggerEvent::Casts));
    assert!(matches!(trigger.subject, Subject::A(Filter::Any)));
    assert_eq!(trigger.cast_number, Some(CastNumber::ByCaster(2)));
    assert_eq!(trigger.whose, Players::EachOpponent);
}

#[test]
fn the_trigger_player_switches_seats_in_both_directions() {
    use vellum_card::Players;
    for (name, other) in [
        ("Ajani's Pridemate", Players::EachOpponent),
        ("Underworld Dreams", Players::You),
    ] {
        let changed = super::mutants(card(name))
            .into_iter()
            .find(|m| m.kind == super::Kind::TriggerPlayer)
            .unwrap();
        assert_eq!(
            changed.def.front().abilities[0].trigger().unwrap().whose,
            other
        );
    }
}

#[test]
fn an_exploit_trigger_has_separate_event_and_subject_mutants() {
    let def = card("Sidisi, Undead Vizier");
    let found = super::mutants(def);
    for field in ["trigger event", "trigger subject"] {
        assert!(
            found
                .iter()
                .any(|m| m.node == format!("ability 1, {field}"))
        );
    }
}

/// The engine tests whose step it is, but only accepts `EachPlayer` with `next_turn`.
/// Rejecting the proposed listener must leave the player site uncovered.
#[test]
fn a_rejected_trigger_player_still_has_a_gap() {
    let found = unmutated(card("Mishra's Bauble"));
    assert!(
        found.contains(&"ability 1, trigger: Players::EachPlayer".to_owned()),
        "{found:?}"
    );
}

#[test]
fn a_reflexive_trigger_reports_its_event_and_subject_even_without_neighbours() {
    let found = unmutated(card("Sample Collector"));
    for what in ["TriggerEvent::Reflexive", "Subject::A"] {
        assert!(
            found.contains(&format!("ability 1, trigger: {what}")),
            "{found:?}"
        );
    }
}
