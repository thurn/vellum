//! Wordings that depend on a number or on the instruction: energy said in symbols or as a
//! number, the spells and abilities a counter lists, a payment with a way out, and the
//! counters a player gets.

use crate::effect::build::target;
use crate::prelude::{
    Ability, Amount, Comparison, Condition, CounterKind, Effect, Players, Replacement, Rewrite,
    TargetSpec, add_player_counters, counter, if_else, you,
};
use crate::render::render_ability;
use vellum_card::CounterEffect;

#[test]
fn six_or_more_energy_is_a_number_and_five_is_symbols() {
    static FIVE: Effect = add_player_counters(you(), CounterKind::Energy, 5);
    static SIX: Effect = add_player_counters(you(), CounterKind::Energy, 6);
    assert_eq!(
        render_ability(&Ability::spell().effect(&FIVE)),
        "You get {E}{E}{E}{E}{E}."
    );
    assert_eq!(
        render_ability(&Ability::spell().effect(&SIX)),
        "You get six {E}."
    );
}

#[test]
fn a_counter_lists_the_spell_and_abilities_it_targets() {
    static COUNTER: Effect = counter(target());
    assert_eq!(
        render_ability(
            &Ability::spell()
                .target(&const { TargetSpec::spell_or_ability() })
                .effect(&COUNTER)
        ),
        "Counter target spell, activated ability, or triggered ability."
    );
}

#[test]
fn target_prompt_keeps_the_spell_and_permanent_in_printed_order() {
    use crate::prelude::{Filter, TargetKind, Types, Zone};
    use crate::render::{render_optional_target_subject, render_target_subject};

    const CREATURE: Filter = Filter::Types(Types::CREATURE);
    const SPELL: Filter = Filter::InZone(Zone::Stack);
    let optional = TargetSpec::up_to_one(
        TargetKind::SpellOrPermanent,
        Filter::AnyOf(&[CREATURE, SPELL]),
    )
    .other();
    assert_eq!(
        render_optional_target_subject(optional, &crate::Words::NONE, None).as_deref(),
        Some("other creature or spell")
    );
    let required = TargetSpec::one(
        TargetKind::SpellOrPermanent,
        Filter::AnyOf(&[SPELL, CREATURE]),
    );
    assert_eq!(
        render_target_subject(required, &crate::Words::NONE, None).as_deref(),
        Some("a spell or creature")
    );
    let either = TargetSpec::one(TargetKind::SpellOrPermanent, Filter::Any);
    assert_eq!(
        render_target_subject(either, &crate::Words::NONE, None).as_deref(),
        Some("a spell or permanent")
    );
    let another = TargetSpec::one(TargetKind::Permanent, CREATURE).other();
    assert_eq!(
        render_target_subject(another, &crate::Words::NONE, None).as_deref(),
        Some("another creature")
    );
}

static GET_ONE: Effect = add_player_counters(you(), CounterKind::Energy, 1);

const fn pay_or_get(needed: u8) -> Effect {
    if_else(
        Condition::Compare(
            Amount::PlayerCounters(Players::You, CounterKind::Energy),
            Comparison::AtLeast,
            Amount::Fixed(needed),
        ),
        &const {
            Effect::Counters(CounterEffect::RemovePlayerCounters {
                player: Players::You,
                kind: Some(CounterKind::Energy),
                count: Amount::Fixed(2),
                up_to: false,
            })
        },
        &GET_ONE,
    )
}

#[test]
fn only_an_exact_mandatory_payment_is_said_as_paying() {
    static EXACT: Effect = pay_or_get(2);
    static UNEQUAL: Effect = pay_or_get(3);
    assert_eq!(
        render_ability(&Ability::spell().effect(&EXACT)),
        "Pay {E}{E}. If you can't, you get {E}."
    );
    assert!(!render_ability(&Ability::spell().effect(&UNEQUAL)).contains("If you can't"));
}

#[test]
fn counters_a_player_gets_may_be_of_any_kind_or_one() {
    let got = |kind| {
        let replacement: &'static Replacement = Box::leak(Box::new(Replacement {
            replaces: crate::Replaced::Counters {
                objects: &crate::Filter::Not(&crate::Filter::Any),
                kind,
                only_effects: false,
                by: None,
                players: Some(Players::You),
            },
            rewrite: Rewrite::Plus(1),
        }));
        render_ability(&Ability::replacing(replacement))
    };
    assert_eq!(
        got(None),
        "If you would get one or more counters, you get that many plus one of each of those \
         kinds of counters instead."
    );
    assert_eq!(
        got(Some(CounterKind::Energy)),
        "If you would get one or more {E}, you get that many plus one {E} instead."
    );
}
