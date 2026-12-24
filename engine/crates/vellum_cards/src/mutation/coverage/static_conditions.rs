//! The number and the filter in a static ability's condition, and which permanents the ability
//! changes, as the last openings of `crate::derive::witness::standing` show them.

use super::standing::assert_openings_kill;
use super::{Kind, assert_no_generated_survivors};

/// Each of these cards had surviving mutants of the kind before its last openings were added.
#[test]
fn generated_scenarios_show_both_sides_of_a_conditions_number() {
    assert_no_generated_survivors(&[
        // "As long as your devotion to white is less than five."
        ("Heliod, Sun-Crowned", Kind::StaticCondition),
        // A station symbol of 4+, met with three charge counters.
        ("Wurmwall Sweeper", Kind::StaticCondition),
        // "As long as this creature has three or more +1/+1 counters on it."
        ("Skyknight Squire", Kind::StaticCondition),
        ("Skyknight Squire", Kind::StaticAffected),
        // "Can't attack or block unless there are three or more Lesson cards in your graveyard."
        ("The Lion-Turtle", Kind::AbilityCondition),
        // "As long as you control another multicolored permanent", beside one of a single color.
        ("Jund Hackblade", Kind::StaticCondition),
    ]);
}

#[test]
fn generated_scenarios_show_whom_a_static_ability_changes() {
    assert_no_generated_survivors(&[
        // The Equipment starts with charge counters.
        ("Excalibur II", Kind::StaticModification),
        // Each player tries to draw a second card in their own turn.
        ("Narset, Parter of Veils", Kind::RulePlayers),
        // The spell that costs less is not a creature spell.
        ("Helm of Awakening", Kind::RuleGoverned),
    ]);
}

#[test]
fn the_openings_beside_a_number_kill_the_mutants_they_are_for() {
    assert_openings_kill(&[
        (
            "Heliod, Sun-Crowned",
            Kind::StaticCondition,
            "Amount::Fixed(4)",
            "with devotion of 4",
        ),
        (
            "Heliod, Sun-Crowned",
            Kind::StaticCondition,
            "Amount::Fixed(6)",
            "with devotion of 5",
        ),
        (
            "Wurmwall Sweeper",
            Kind::StaticCondition,
            "Amount::Fixed(3)",
            "with 3 counters",
        ),
        (
            "The Lion-Turtle",
            Kind::AbilityCondition,
            "Amount::Fixed(2)",
            "with 2 counted cards in the graveyard",
        ),
        (
            "Jund Hackblade",
            Kind::StaticCondition,
            "colors Filter::Colored",
            "with 0 counted permanents and",
        ),
        (
            "Spider-Ham, Peter Porker",
            Kind::StaticAffected,
            "filter part 0 filter subtype Aura",
            "beside permanents its filter tells apart",
        ),
        // With two artifacts the mana ability is not offered.
        (
            "Mox Opal",
            Kind::AbilityCondition,
            "condition negated",
            "mana ability 0 not offered",
        ),
    ]);
}
