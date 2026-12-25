// Generated from the card store by `just card header`: notes go below the end marker.
//! Syr Ginger, the Meal Ender {2}
//! Legendary Artifact Creature — Food Knight, 3/1
//!
//! Syr Ginger has trample, hexproof, and haste as long as an opponent controls a planeswalker.
//! Whenever another artifact you control is put into a graveyard from the battlefield, put a +1/+1
//! counter on Syr Ginger and scry 1.
//! {2}, {T}, Sacrifice Syr Ginger: You gain life equal to its power.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ANOTHER_ARTIFACT_DIES: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::You),
    ])),
);

/// "An opponent controls a planeswalker".
const OPPOSING_PLANESWALKER: Condition = Condition::Compare(
    Amount::Count(&permanents(Filter::All(&[
        Filter::Types(Types::PLANESWALKER),
        Filter::Whose(&Players::EachOpponent),
    ]))),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::SyrGingerTheMealEnder
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(OPPOSING_PLANESWALKER),
            modifications: &[Modification::AddKeywords(
                Keywords::TRAMPLE
                    .union(Keywords::HEXPROOF)
                    .union(Keywords::HASTE),
            )],
        }),
        Ability::triggered(&ANOTHER_ARTIFACT_DIES).effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            scry(you(), 1),
        ])),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE])).effect(
            &Effect::GainLife {
                player: you(),
                amount: Amount::Power(this()),
            },
        ),
    ])
    .card();
