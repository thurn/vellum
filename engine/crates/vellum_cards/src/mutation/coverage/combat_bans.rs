//! Creatures that a card stops from attacking or blocking, and ones that nothing can block, as
//! the last openings of `crate::derive::witness::standing` play them.

use super::standing::assert_openings_kill;
use super::{CARDS, Kind, assert_no_generated_survivors, mutants};
use crate::mutation::neighbours::unmutated;

/// Each of these cards had surviving mutants of the kind before its last openings were added.
#[test]
fn generated_scenarios_show_which_creature_cant_attack_or_block() {
    assert_no_generated_survivors(&[
        // "Target creature can't block this turn."
        ("Summit Intimidator", Kind::RuleGoverned),
        ("War Squeak", Kind::RuleGoverned),
        // Creates a token with "This token can't block."
        ("Heroes of the Revel", Kind::RuleGoverned),
        // "Creatures without flying can't attack."
        ("Magus of the Moat", Kind::RuleGoverned),
    ]);
}

/// The target of "can't block this turn" is a node of the card, so some mutant bans another
/// object, and the landing rule finds nothing that no mutant changes.
#[test]
fn a_target_that_cant_block_has_a_neighbour() {
    for card in ["Summit Intimidator", "War Squeak"] {
        let def = CARDS.get(card).expect("the card has a definition");
        assert!(
            mutants(def)
                .iter()
                .any(|m| m.kind == Kind::RuleGoverned && m.neighbour.ends_with("Objects::This")),
            "{card}"
        );
        assert_eq!(unmutated(def), Vec::<String>::new(), "{card}");
    }
}

#[test]
fn the_combat_openings_kill_the_mutants_they_are_for() {
    assert_openings_kill(&[
        (
            "Summit Intimidator",
            Kind::RuleGoverned,
            "Objects::This",
            "attack past the target",
        ),
        (
            "Summit Intimidator",
            Kind::RuleGoverned,
            "attack",
            "attack past the target",
        ),
        (
            "Heroes of the Revel",
            Kind::RuleGoverned,
            "attack",
            "defend with",
        ),
        (
            "Heroes of the Revel",
            Kind::RuleGoverned,
            "Objects::AttachedTo",
            "defend with",
        ),
        (
            "Magus of the Moat",
            Kind::RuleGoverned,
            "filter part 1 not filter keywords",
            "attack with",
        ),
    ]);
}
