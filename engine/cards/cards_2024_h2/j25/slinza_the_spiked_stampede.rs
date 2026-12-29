// Generated from the card store by `just card header`: notes go below the end marker.
//! Slinza, the Spiked Stampede {4}{G}
//! Legendary Creature — Beast, 5/5
//!
//! Beast spells you cast cost {2} less to cast.
//! Each other Beast creature you control enters with an additional +1/+1 counter on it.
//! Whenever Slinza or another creature with power 4 or greater enters, you may pay {1}{R/G}. When
//! you do, Slinza fights target creature you don't control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BIG_CREATURE_ENTERS: Trigger = Trigger::of(
    TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::stat(Stat::Power, Comparison::AtLeast, StatValue::Number(4)),
    ])),
);

pub static CARD: CardDef = Printed::SlinzaTheSpikedStampede
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Subtype(Subtype::Beast),
            SpellCost::Less(2),
        )),
        Ability::replacing(&Replacement::others_enter_with_counters(
            &Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Beast),
                Filter::Whose(&Players::You),
            ]),
            CounterKind::PlusOne,
            &Amount::Fixed(1),
        )),
        Ability::triggered(&BIG_CREATURE_ENTERS).effect(&sequence(&[
            may_pay(you(), mana("{1}{R/G}")),
            reflexive(Condition::Did, 3),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Not(&Filter::Whose(&Players::You)),
            ])))
            .effect(&fight(this(), target())),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();
