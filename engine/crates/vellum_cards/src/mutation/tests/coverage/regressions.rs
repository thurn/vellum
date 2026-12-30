//! Real-card generated mutation regressions split out of `coverage.rs` to stay under the
//! file-length limit.

use super::{Kind, assert_generated_kills_at};

/// Generated scenarios kill cost-part, activated-generic and mana-product mutants for land
/// abilities, token activations, and multi-color or multi-term mana abilities.
#[test]
fn generated_cost_part_activated_generic_and_mana_product_regressions() {
    assert_generated_kills_at(
        &[
            ("Strip Mine", Kind::CostPart, "ability 1, cost", Some(4)),
            ("Tormod's Crypt", Kind::CostPart, "ability 0, cost", Some(4)),
            (
                "Tormod's Crypt",
                Kind::ActivatedGeneric,
                "ability 0, cost",
                Some(1),
            ),
            (
                "Psionic Gift",
                Kind::ActivatedGeneric,
                "granted ability 0, cost",
                Some(1),
            ),
            (
                "Mintstrosity",
                Kind::ActivatedGeneric,
                "Food Token: ability 0, cost",
                Some(2),
            ),
            (
                "Mintstrosity",
                Kind::CostPart,
                "Food Token: ability 0, cost",
                Some(4),
            ),
            (
                "Sylvan Caryatid",
                Kind::ManaProduct,
                "ability 0, mana product",
                Some(2),
            ),
            (
                "Skycloud Expanse",
                Kind::ManaProduct,
                "ability 0, mana product",
                Some(2),
            ),
        ],
        false,
    );
}

/// Generated scenarios kill token mana/activation mutants (Powerstone and Mutagen tokens),
/// crew/saddle `CostPart` bounds, mentor `TargetFilter`, storm `CopyTargets`, hidden-choice
/// `ChoiceVisibility`, required-choice `ChoiceOptional`, and `SearchFilter` under
/// `Seen::ByOracles`.
#[test]
fn generated_token_mana_crew_target_choice_search_and_copy_regressions() {
    assert_generated_kills_at(
        &[
            (
                "Argothian Opportunist",
                Kind::ManaProduct,
                "Powerstone Token",
                None,
            ),
            (
                "Argothian Opportunist",
                Kind::CostPart,
                "Powerstone Token",
                None,
            ),
            ("Zoo Escapees", Kind::CostPart, "Mutagen Token", None),
            (
                "Zoo Escapees",
                Kind::ActivatedGeneric,
                "Mutagen Token",
                None,
            ),
            ("Zoo Escapees", Kind::TargetFilter, "Mutagen Token", None),
            ("Zoo Escapees", Kind::TargetOptional, "Mutagen Token", None),
            (
                "Bomat Bazaar Barge",
                Kind::CostPart,
                "ability 1, cost",
                None,
            ),
            ("Caustic Bronco", Kind::CostPart, "ability 1, cost", None),
            ("Blade Instructor", Kind::TargetFilter, "ability 0", None),
            ("Brain Freeze", Kind::CopyTargets, "ability 1", None),
            ("Stoneforge Mystic", Kind::SearchFilter, "ability 0", None),
            (
                "Stoneforge Mystic",
                Kind::ChoiceVisibility,
                "ability 1",
                None,
            ),
            ("Elite Spellbinder", Kind::ChoiceOptional, "ability 0", None),
        ],
        false,
    );
}

/// Generated scenarios kill `RulePlayers`, `RuleGoverned`, `StaticAffected`, `StaticCondition`,
/// `ReplacementEvent`, `Keyword` (Devoid, Convoke, Improvise) and `FreeCast` (Suspend) mutants
/// under `Seen::ByOracles`.
#[test]
fn generated_rules_conditions_replacements_keywords_and_suspend_regressions() {
    assert_generated_kills_at(
        &[
            (
                "Rampaging Ferocidon",
                Kind::RulePlayers,
                "ability 0, rule",
                None,
            ),
            (
                "Thought Devourer",
                Kind::RulePlayers,
                "ability 0, rule",
                None,
            ),
            (
                "Thought Devourer",
                Kind::RuleGoverned,
                "ability 0, rule",
                None,
            ),
            (
                "Psionic Gift",
                Kind::StaticAffected,
                "ability 1, affected",
                None,
            ),
            (
                "Elvish Reclaimer",
                Kind::StaticCondition,
                "ability 0, condition",
                None,
            ),
            (
                "Scrapwork Mutt",
                Kind::ReplacementEvent,
                "ability 1, step 2",
                None,
            ),
            ("Living End", Kind::FreeCast, "ability 2, step 0", None),
            ("Culling Drone", Kind::Keyword, "keyword", None),
            ("Loxodon Restorer", Kind::Keyword, "keyword", None),
            ("Barricade Breaker", Kind::Keyword, "keyword", None),
        ],
        true,
    );
}
