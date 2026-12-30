//! Real-card regressions for target filter and target optionality mutation coverage.

use super::{
    Kind, Seen, assert_no_generated_survivors, expected, generated_for, killed_as, mutants,
};
use crate::CARDS;

#[test]
fn target_filter_and_optional_regressions() {
    assert_no_generated_survivors(&[
        // Single-leaf enchantment target on an enters trigger needs a non-creature enchantment.
        ("Monk Realist", Kind::TargetFilter),
        // Graveyard enchantment target needs a non-creature enchantment in the graveyard and
        // an unavailable bare position.
        ("Skull of Orm", Kind::TargetFilter),
        ("Skull of Orm", Kind::TargetOptional),
        // "Artifact or enchantment" with a non-creature partner for each branch and an
        // unavailable bare position.
        ("Disempower", Kind::TargetFilter),
        ("Disempower", Kind::TargetOptional),
        // Spell-targeting filters across instant/sorcery, creature/planeswalker, controller,
        // modal spell targets, and battlefield activated counterspells.
        ("Flusterstorm", Kind::TargetFilter),
        ("Flusterstorm", Kind::TargetOptional),
        ("Subtlety", Kind::TargetFilter),
        ("Subtlety", Kind::TargetOptional),
        ("Double Major", Kind::TargetFilter),
        ("Double Major", Kind::TargetOptional),
        ("Warping Wail", Kind::TargetFilter),
        ("Warping Wail", Kind::TargetOptional),
        ("Red Elemental Blast", Kind::TargetFilter),
        ("Red Elemental Blast", Kind::TargetOptional),
        ("Stromgald Cabal", Kind::TargetFilter),
        ("Stromgald Cabal", Kind::TargetOptional),
        ("Glen Elendra Archmage", Kind::TargetFilter),
        ("Glen Elendra Archmage", Kind::TargetOptional),
        ("Soulsworn Jury", Kind::TargetFilter),
        ("Soulsworn Jury", Kind::TargetOptional),
    ]);
}

#[test]
fn spell_target_predicates_and_optionality_killed_under_oracles() {
    for (card, kind) in [
        ("Flusterstorm", Kind::TargetFilter),
        ("Subtlety", Kind::TargetFilter),
        ("Subtlety", Kind::TargetOptional),
        ("Double Major", Kind::TargetFilter),
        ("Warping Wail", Kind::TargetFilter),
        ("Warping Wail", Kind::TargetOptional),
        ("Stromgald Cabal", Kind::TargetFilter),
        ("Stromgald Cabal", Kind::TargetOptional),
    ] {
        let def = CARDS.get(card).expect("regression card has a definition");
        let scenarios: Vec<_> = generated_for(card).collect();
        let baseline = expected(scenarios.clone());
        assert_eq!(baseline.len(), scenarios.len(), "{card} must replay");
        let mut checked = 0;
        for m in mutants(def).into_iter().filter(|m| m.kind == kind) {
            assert!(
                killed_as(m.def, &baseline, Seen::ByOracles),
                "{card}: {kind:?} survived under Seen::ByOracles: {}: {}",
                m.node,
                m.neighbour
            );
            checked += 1;
        }
        assert!(checked > 0, "{card}: expected at least one {kind:?} mutant");
    }
}

/// "Target attacking or blocking creature" aimed at a creature that only blocks.
#[test]
fn generated_targets_include_a_blocker_as_well_as_an_attacker() {
    assert_no_generated_survivors(&[
        ("Puncturing Light", Kind::TargetFilter),
        ("Heavy Ballista", Kind::TargetFilter),
        ("Divine Verdict", Kind::TargetFilter),
    ]);
}
