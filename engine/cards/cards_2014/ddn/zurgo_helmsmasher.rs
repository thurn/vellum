// Generated from the card store by `just card header`: notes go below the end marker.
//! Zurgo Helmsmasher {2}{R}{W}{B}
//! Legendary Creature — Orc Warrior, 7/2
//!
//! Haste
//! Zurgo attacks each combat if able.
//! During your turn, Zurgo has indestructible.
//! Whenever a creature dealt damage by Zurgo this turn dies, put a +1/+1 counter on Zurgo.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZurgoHelmsmasher
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(this()),
            when: When::AsUsual,
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::TurnOf(Players::You)),
            modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
        }),
        Ability::triggered(&Trigger::of(
            vellum_card::TriggerEvent::Dies,
            vellum_card::Subject::A(Filter::All(&[
                creature(),
                Filter::DealtDamageByThisThisTurn,
            ])),
        ))
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .wordings(&[
        Wording::of(0).short_name(),
        Wording::of(1).short_name(),
        Wording::of(2).short_name(),
    ])
    .card();
