//! Static abilities, permission to attack past blockers and "until end of turn", as the last
//! openings of `crate::derive::witness::standing` and `crate::derive::witness::expiry` play
//! them.

use super::{
    CARDS, Kind, Seen, assert_no_generated_survivors, expected, generated_for, killed_as, mutants,
};

/// Each of these cards had surviving mutants of the kind before its last openings were added.
#[test]
fn generated_scenarios_show_who_a_static_ability_is_about() {
    assert_no_generated_survivors(&[
        // The opponent gives a creature first strike after the Archetype took it away.
        ("Archetype of Courage", Kind::StaticAffected),
        ("Archetype of Courage", Kind::StaticModification),
        // Dash's haste, seen before the end step returns the creature.
        ("Flamerush Rider", Kind::StaticAffected),
        // The opponent's one untapped creature can't block an attacker with this restriction.
        ("Treetop Rangers", Kind::RuleGoverned),
    ]);
}

/// Each case's opening, the generated plays whose name contains it, alone kills every mutant
/// of that kind whose name contains `neighbour`, in a way the oracles see.
pub(super) fn assert_openings_kill(cases: &[(&str, Kind, &str, &str)]) {
    for &(card, kind, neighbour, opening) in cases {
        let def = CARDS.get(card).expect("the card has a definition");
        let plays: Vec<_> = generated_for(card)
            .filter(|play| play.name.contains(opening))
            .collect();
        assert!(!plays.is_empty(), "{card}: no opening {opening}");
        let baseline = expected(plays.clone());
        assert_eq!(baseline.len(), plays.len(), "{card} must replay");
        let found: Vec<_> = mutants(def)
            .into_iter()
            .filter(|m| m.kind == kind && m.neighbour.contains(neighbour))
            .collect();
        assert!(!found.is_empty(), "{card}: no mutant {neighbour}");
        for mutant in found {
            assert!(
                killed_as(mutant.def, &baseline, Seen::ByOracles),
                "{card}: {opening} does not kill {}: {neighbour}",
                mutant.node
            );
        }
    }
}

#[test]
fn the_last_openings_kill_the_mutants_they_are_for() {
    assert_openings_kill(&[
        (
            "Blind Creeper",
            Kind::ModifyDuration,
            "lasting UntilYourNextTurn",
            "opponent casts an instant on your turn",
        ),
        (
            "Psionic Gift",
            Kind::StaticAffected,
            "all creatures",
            "enchant one of two creatures",
        ),
        (
            "Slip Through Space",
            Kind::RuleGoverned,
            "blocked by at least two",
            "make a lone attacker unblockable",
        ),
        (
            "Mardu Scout",
            Kind::StaticAffected,
            "all creatures",
            "and stop with the stack empty",
        ),
    ]);
}

/// A spell's own cost reduction, as affinity is, applies to its caster and to itself however
/// widely it is written, so those neighbours are not made. The ones that change what the spell
/// costs still are, and are killed.
#[test]
fn a_spells_own_cost_has_only_mutants_that_change_it() {
    let rule = |card: &str| -> Vec<String> {
        let def = CARDS.get(card).expect("the card has a definition");
        mutants(def)
            .into_iter()
            .filter(|m| matches!(m.kind, Kind::RulePlayers | Kind::RuleGoverned))
            .map(|m| m.neighbour)
            .collect()
    };
    let monitor = rule("Thought Monitor");
    assert!(monitor.iter().any(|m| m.contains("EachOpponent")));
    assert!(!monitor.iter().any(|m| m.contains("EachPlayer")));
    assert!(!monitor.iter().any(|m| m.contains("filter creatures")));
    // An instant is no creature spell, so for it that filter takes the reduction away.
    let bend = rule("Bolt Bend");
    assert!(bend.iter().any(|m| m.contains("EachOpponent")), "{bend:?}");
    assert!(!bend.iter().any(|m| m.contains("EachPlayer")), "{bend:?}");
    assert!(
        bend.iter().any(|m| m.contains("filter creatures")),
        "{bend:?}"
    );
    // A permanent's reduction of other spells keeps every neighbour.
    let construct = rule("Foundry Inspector");
    assert!(
        construct.iter().any(|m| m.contains("EachPlayer")),
        "{construct:?}"
    );
    assert_no_generated_survivors(&[("Thought Monitor", Kind::RulePlayers)]);
}

/// "Lose first strike" beside "can't have first strike" changes nothing, so the Archetype has no
/// mutant without it, and keeps the one without "can't have".
#[test]
fn losing_a_keyword_that_cant_be_had_has_no_mutant() {
    let archetype = CARDS
        .get("Archetype of Courage")
        .expect("the card has a definition");
    let named = |neighbour: &str| {
        mutants(archetype)
            .iter()
            .any(|m| m.node == "ability 1, modification" && m.neighbour == neighbour)
    };
    assert!(!named("0 drop"));
    assert!(named("1 drop"));
}
