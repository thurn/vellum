//! Two replacements that give other permanents counters on each side of one mana value.

use crate::continuous::Replacement;
use crate::definition::{CardDef, Face, card};
use crate::effect::build::{creature, yours};
use crate::effect::{Amount, Condition, Players};
use crate::filter::stat::{mana_value_at_least, mana_value_at_most, power_at_most};
use crate::render::render;
use crate::{Ability, CounterKind, Filter, Types};

/// The two replacements over the creatures with power 2 or less that you control.
static LOW: Replacement = Replacement::others_enter_with_counters(
    &Filter::All(&[creature(), yours(), power_at_most(2), mana_value_at_most(4)]),
    CounterKind::PlusOne,
    &Amount::Fixed(1),
);
static HIGH: Replacement = Replacement::others_enter_with_counters(
    &Filter::All(&[
        creature(),
        yours(),
        power_at_most(2),
        mana_value_at_least(5),
    ]),
    CounterKind::PlusOne,
    &Amount::Fixed(3),
);
static YOUR_TURN: Condition = Condition::TurnOf(Players::You);

#[test]
fn a_split_by_mana_value_keeps_the_filters_own_or() {
    static SPLIT: CardDef = card(
        "Test Engine",
        &[Face::EMPTY.types(Types::ARTIFACT).abilities(&[
            Ability::replacing(&LOW),
            Ability::replacing(&HIGH).in_paragraph_before(),
        ])],
    );
    let text = render(&SPLIT);
    assert!(text.contains("power 2 or less"), "{text}");
    assert!(text.contains("Otherwise, it enters with three"), "{text}");
}

#[test]
fn a_conditional_replacement_is_not_said_without_its_condition() {
    static SPLIT: CardDef = card(
        "Test Engine",
        &[Face::EMPTY.types(Types::ARTIFACT).abilities(&[
            Ability::replacing(&LOW),
            Ability::replacing(&HIGH)
                .only_if(&YOUR_TURN)
                .in_paragraph_before(),
        ])],
    );
    let text = render(&SPLIT);
    assert!(!text.contains("Otherwise"), "{text}");
}
