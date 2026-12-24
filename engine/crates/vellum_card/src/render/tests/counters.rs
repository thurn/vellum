//! The words of counters of every kind: counted, doubled, taken from among permanents and put
//! for damage prevented, and the word for an object with no color.

use super::render_ability;
use crate::effect::build::{
    add_mana_of_kind, double_each_kind_of_counter, modify, permanents, this, you,
};
use crate::phrases::creature_you_control;
use crate::{
    Ability, Amount, Colors, Cost, CostPart, CounterKind, Duration, Filter, ManaColor, ManaCost,
    Modification, Objects, Replacement, Types,
};

#[test]
fn a_count_of_every_kind_names_no_kind() {
    static ADD: crate::Effect = add_mana_of_kind(
        you(),
        ManaColor::Colorless,
        Amount::AllCounters(&Objects::This),
    );
    assert_eq!(
        render_ability(&Ability::spell().effect(&ADD)),
        "Add {C} for each counter on this spell."
    );
}

#[test]
fn each_kind_of_counter_is_doubled() {
    static DOUBLE: crate::Effect = double_each_kind_of_counter(permanents(creature_you_control()));
    assert_eq!(
        render_ability(&Ability::spell().effect(&DOUBLE)),
        "Double the number of each kind of counter on each creature you control."
    );
}

#[test]
fn counters_are_removed_from_among_permanents() {
    static PARTS: &[CostPart] = &[CostPart::remove_counters_among(
        CounterKind::PlusOne,
        2,
        Filter::Types(Types::ARTIFACT),
    )];
    static DRAW: crate::Effect = crate::effect::build::draw(you(), 1);
    assert_eq!(
        render_ability(&Ability::activated(Cost::of(ManaCost::NONE, PARTS)).effect(&DRAW)),
        "Remove two +1/+1 counters from among artifacts you control: Draw a card."
    );
}

#[test]
fn one_counter_is_removed_from_a_permanent() {
    static PARTS: &[CostPart] = &[CostPart::remove_counter_from(
        CounterKind::PlusOne,
        Filter::Types(Types::CREATURE),
    )];
    static DRAW: crate::Effect = crate::effect::build::draw(you(), 1);
    assert_eq!(
        render_ability(&Ability::activated(Cost::of(ManaCost::NONE, PARTS)).effect(&DRAW)),
        "Remove a +1/+1 counter from a creature you control: Draw a card."
    );
}

#[test]
fn counters_of_any_kinds_name_no_kind() {
    static PARTS: &[CostPart] = &[CostPart::remove_any_counters_among(
        6,
        Filter::Types(Types::CREATURE),
    )];
    static DRAW: crate::Effect = crate::effect::build::draw(you(), 1);
    assert_eq!(
        render_ability(&Ability::activated(Cost::of(ManaCost::NONE, PARTS)).effect(&DRAW)),
        "Remove six counters from among creatures you control: Draw a card."
    );
}

#[test]
fn an_amount_lowers_toughness_alone() {
    static ARTIFACTS: crate::Amount =
        crate::Amount::Count(&permanents(Filter::Types(Types::ARTIFACT)));
    static SHRINK: crate::Effect = modify(
        this(),
        &[Modification::minus_pt_by(
            &crate::Amount::Fixed(0),
            &ARTIFACTS,
        )],
        Duration::EndOfTurn,
    );
    assert_eq!(
        render_ability(&Ability::activated(Cost::TAP).effect(&SHRINK)),
        "{T}: This permanent gets -0/-X until end of turn, where X is the number of artifacts on the battlefield."
    );
}

#[test]
fn prevented_damage_puts_counters() {
    static PREVENTS: Replacement = Replacement::prevents_damage_for_counters(CounterKind::PlusOne);
    assert_eq!(
        render_ability(&Ability::replacing(&PREVENTS)),
        "If damage would be dealt to this permanent, prevent that damage and put that many \
         +1/+1 counters on it."
    );
}

#[test]
fn an_object_with_no_color_becomes_colorless() {
    static FADE: crate::Effect = modify(
        this(),
        &[Modification::SetColors(Colors::NONE)],
        Duration::EndOfTurn,
    );
    assert_eq!(
        render_ability(&Ability::activated(Cost::TAP).effect(&FADE)),
        "{T}: This permanent becomes colorless until end of turn."
    );
}
