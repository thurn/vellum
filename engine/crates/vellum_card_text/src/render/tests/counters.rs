//! The words of counters of every kind: counted, doubled, taken from among permanents and put
//! for damage prevented, and the word for an object with no color.

use super::render_ability;
use crate::effect::build::{
    add_mana_of_kind, double_each_kind_of_counter, modify, permanents, this, you,
};
use crate::phrases::creature_you_control;
use crate::{
    Ability, Amount, Colors, Comparison, Condition, Cost, CostPart, CounterKind, Duration, Filter,
    ManaColor, ManaCost, Modification, Objects, PaidAmount, Players, Replacement, Types,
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
fn the_most_poison_among_opponents_is_what_an_opponent_has() {
    const CORRUPTED: Condition = Condition::Compare(
        Amount::Most(
            Players::EachOpponent,
            &Amount::PlayerCounters(Players::You, CounterKind::Poison),
        ),
        Comparison::AtLeast,
        Amount::Fixed(3),
    );
    static DRAW: crate::Effect =
        crate::effect::build::if_then(CORRUPTED, &const { crate::effect::build::draw(you(), 1) });
    assert_eq!(
        render_ability(&Ability::spell().effect(&DRAW)),
        "If an opponent has three or more poison counters, draw a card."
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
fn prevented_combat_damage_from_creature_puts_a_counter() {
    static MATCH: crate::DamageMatch = crate::DamageMatch {
        source: Filter::Types(Types::CREATURE),
        to: Some(crate::Recipients::Permanents(Objects::This)),
        combat: Some(true),
    };
    static PREVENTS: Replacement =
        Replacement::prevents_damage_matching_for_a_counter(&MATCH, CounterKind::PlusOne);
    assert_eq!(
        render_ability(&Ability::replacing(&PREVENTS)),
        "If a creature would deal combat damage to this permanent, prevent that damage and put a \
         +1/+1 counter on this permanent."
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

/// Sovereign Okinec Ahau's and Kutzil, Malamet Exemplar's sentences, and Warden of the Inner
/// Sky's condition.
#[test]
fn a_base_power_is_each_creatures_own() {
    use crate::filter::stat::power_above_base;
    use crate::{Condition, Keywords, LayerSpec, Players, Trigger};
    const RAISED: Filter = Filter::All(&[creature_you_control(), power_above_base()]);
    static GROW: crate::Effect = crate::Effect::AddCounters {
        objects: permanents(RAISED),
        kind: CounterKind::PlusOne,
        count: Amount::OfEach(&Amount::Difference(
            &Amount::Power(Objects::Each),
            &Amount::BasePower(Objects::Each),
        )),
    };
    static DRAW: crate::Effect = crate::effect::build::draw(you(), 1);
    static DAMAGE: Trigger = Trigger::combat_damage_batch(RAISED, Players::EachPlayer);
    static FLIES: LayerSpec = LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::AllCounters(&Objects::This),
            crate::Comparison::AtLeast,
            Amount::Fixed(3),
        )),
        modifications: &[Modification::AddKeywords(Keywords::FLYING)],
    };
    assert_eq!(
        render_ability(&Ability::triggered(&Trigger::ATTACKS).effect(&GROW)),
        "Whenever this permanent attacks, for each creature you control with power greater than \
         that creature's base power, put a number of +1/+1 counters on that creature equal to the \
         difference."
    );
    assert_eq!(
        render_ability(&Ability::triggered(&DAMAGE).effect(&DRAW)),
        "Whenever one or more creatures you control each with power greater than its base power \
         deals combat damage to a player, draw a card."
    );
    assert_eq!(
        render_ability(&Ability::static_ability(&FLIES)),
        "As long as this permanent has three or more counters on it, it has flying."
    );
}

/// "Remove one or more +1/+1 counters from among artifacts you control: Target player adds that
/// much {C}."
#[test]
fn one_or_more_counters_from_among_permanents_make_that_much_mana() {
    const COST: Cost = Cost::of_parts(&[CostPart::remove_counters_among_x(
        CounterKind::PlusOne,
        Filter::Types(Types::ARTIFACT),
    )]);
    static ADD: crate::Effect = add_mana_of_kind(
        you(),
        ManaColor::Colorless,
        Amount::Paid(PaidAmount::CountersPaid),
    );
    let ability = Ability::activated(COST).x_not_zero().effect(&ADD);
    assert_eq!(
        render_ability(&ability),
        "Remove one or more +1/+1 counters from among artifacts you control: Add that much {C}."
    );
}

/// "Whenever you cast a spell that targets one or more creatures, put that many +1/+1 counters on
/// this": an ability that counts the targets says "one or more" of them.
#[test]
fn a_cast_that_counts_its_targets_says_one_or_more() {
    use crate::{Recipients, Trigger};
    const CREATURES: Recipients =
        Recipients::Permanents(permanents(Filter::Types(Types::CREATURE)));
    static CASTS: Trigger = Trigger::casts(
        Players::You,
        Filter::Targets {
            what: &CREATURES,
            only: false,
        },
    );
    static GROW: crate::Effect = crate::Effect::AddCounters {
        objects: Objects::This,
        kind: CounterKind::PlusOne,
        count: Amount::Carried,
    };
    assert_eq!(
        render_ability(&Ability::triggered(&CASTS).effect(&GROW)),
        "Whenever you cast a spell that targets one or more creatures, put that many +1/+1 \
         counters on this permanent."
    );
}
