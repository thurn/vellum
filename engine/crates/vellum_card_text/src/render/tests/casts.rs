use super::one_face;
use crate::characteristics::Types;
use crate::definition::{CardDef, Face};
use crate::prelude::{
    Ability, Amount, Comparison, Condition, CounterKind, Effect, Filter, Objects, PaidAmount,
    Players, Trigger, counter, mana,
};
use crate::render::{render, render_ability};

/// Chalice of the Void's second ability: a cast trigger whose spell's mana value is compared
/// with an amount read for the artifact ([`crate::StatValue::Amount`]).
#[test]
fn a_mana_value_equal_to_an_amount_renders_as_its_oracle_sentence() {
    static CHARGE: Amount = Amount::Counters(Objects::This, CounterKind::Charge);
    static CHALICE: Ability = Ability::triggered(&Trigger::casts(
        Players::EachPlayer,
        Filter::stat(
            crate::Stat::ManaValue,
            crate::Comparison::Equal,
            crate::StatValue::Amount(&CHARGE),
        ),
    ))
    .effect(&counter(Objects::TriggeredOn));
    assert_eq!(
        render_ability(&CHALICE),
        "Whenever a player casts a spell with mana value equal to the number of charge counters \
         on this permanent, counter that spell."
    );
}

#[test]
fn spent_mana_condition_and_zero_mana_spent_render_as_oracle_text() {
    static VIBRANCE_RED: Ability = Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::SpentMana(mana("{R}{R}")))
        .effect(&Effect::GainLife {
            player: Players::You,
            amount: Amount::Fixed(2),
        });
    static LAVINIA_TRIGGER: Ability =
        Ability::triggered(&Trigger::casts(Players::EachOpponent, Filter::Any))
            .only_if(&Condition::Compare(
                Amount::Paid(PaidAmount::ManaSpent(Objects::TriggeredOn)),
                Comparison::Equal,
                Amount::Fixed(0),
            ))
            .effect(&counter(Objects::TriggeredOn));
    assert_eq!(
        render_ability(&VIBRANCE_RED),
        "When this permanent enters, if {R}{R} was spent to cast it, you gain 2 life."
    );
    assert_eq!(
        render_ability(&LAVINIA_TRIGGER),
        "Whenever an opponent casts a spell, if no mana was spent to cast it, counter that spell."
    );
}

#[test]
fn a_fixed_cast_limit_renders_the_first_prohibited_mana_value() {
    use crate::{Governed, RuleChange, Types, When};

    static LIMIT: Ability = Ability::rule_change(&RuleChange {
        players: Players::EachPlayer,
        what: Governed::CastSpells(Filter::All(&[
            Filter::Not(&Filter::Types(Types::CREATURE)),
            Filter::stat(
                crate::Stat::ManaValue,
                crate::Comparison::MoreThan,
                crate::StatValue::Amount(&Amount::Fixed(3)),
            ),
        ])),
        when: When::Never,
    });
    assert_eq!(
        render_ability(&LIMIT),
        "Noncreature spells with mana value 4 or greater can't be cast."
    );
}

/// What opponents can't cast or block with, by whether a mana value is odd or even.
#[test]
fn opponents_restricted_by_parity_render_in_the_plural() {
    use crate::{Governed, Objects, Players, RuleChange, Types, When, Zone};

    static CASTS: Ability = Ability::rule_change(&RuleChange {
        players: Players::EachOpponent,
        what: Governed::CastSpells(vellum_card::prelude::mana_value_even()),
        when: When::Never,
    });
    static BLOCKS: Ability = Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
                vellum_card::prelude::mana_value_odd(),
            ]),
        }),
        when: When::Never,
    });
    assert_eq!(
        render_ability(&CASTS),
        "Your opponents can't cast spells with even mana values."
    );
    assert_eq!(
        render_ability(&BLOCKS),
        "Your opponents can't block with creatures with odd mana values."
    );
}

/// Amazing Spider-Man's web-slinging for other spells.
#[test]
fn a_given_keyword_cost_renders_as_oracle_text() {
    static GIVEN: crate::RuleChange = crate::RuleChange::spells_have(
        crate::Players::You,
        Filter::All(&[
            Filter::Supertypes(crate::Supertypes::LEGENDARY),
            Filter::Colored,
        ]),
        crate::CostKeyword::WebSlinging,
        crate::mana("{G}{W}{U}"),
    );
    assert_eq!(
        render_ability(&Ability::rule_change(&GIVEN)),
        "Each legendary spell you cast that's one or more colors has web-slinging {G}{W}{U}."
    );
}

/// Ezio Auditore da Firenze's freerunning for other spells, which one quality names.
#[test]
fn a_keyword_cost_given_to_spells_of_one_quality_renders_in_the_plural() {
    static GIVEN: crate::RuleChange = crate::RuleChange::spells_have(
        crate::Players::You,
        Filter::Subtype(crate::Subtype::Assassin),
        crate::CostKeyword::Freerunning,
        crate::mana("{B}{B}"),
    );
    assert_eq!(
        render_ability(&Ability::rule_change(&GIVEN)),
        "Assassin spells you cast have freerunning {B}{B}."
    );
}

/// The creature that Scarlet Spider's web-slinging returned.
#[test]
fn a_creature_a_keyword_cost_returned_renders_as_oracle_text() {
    static RETURNED: CardDef = one_face(
        "Test Spider",
        &[Face::EMPTY
            .types(Types::CREATURE)
            .casting(&[crate::CastingOption::keyed(
                crate::CostKeyword::WebSlinging,
                crate::mana("{R}{G}"),
            )])
            .abilities(&[
                Ability::replacing(&crate::Replacement::enters_with_counters(
                    crate::CounterKind::PlusOne,
                    &crate::Amount::ManaValue(crate::Objects::Paid(
                        crate::CostAction::ReturnToHand,
                    )),
                ))
                .only_if(&crate::Condition::Paid(crate::CastingKind::WebSlinging)),
            ])],
    );
    let text = render(&RETURNED);
    assert!(
        text.ends_with(
            "cast using web-slinging, it enters with X +1/+1 counters on it, where X is the mana \
             value of the returned creature."
        ),
        "{text}"
    );
}

#[test]
fn mana_spent_thresholds_and_sources_are_said_in_words() {
    static ADAMANT: Ability = Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::SpentMana(mana("{W}{W}{W}")))
        .effect(&Effect::GainLife {
            player: Players::You,
            amount: Amount::Fixed(2),
        });
    static TREASURE: Ability = Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Paid(PaidAmount::ManaSpentFrom {
                objects: Objects::This,
                from: crate::Subtype::Treasure,
            }),
            Comparison::MoreThan,
            Amount::Fixed(0),
        ))
        .effect(&Effect::GainLife {
            player: Players::You,
            amount: Amount::Fixed(2),
        });
    assert_eq!(
        render_ability(&ADAMANT),
        "When this permanent enters, if at least three white mana was spent to cast this \
         permanent, you gain 2 life."
    );
    assert_eq!(
        render_ability(&TREASURE),
        "When this permanent enters, if mana from a Treasure was spent to cast it, you gain 2 life."
    );
}
