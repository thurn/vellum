// Generated from the card store by `just card header`: notes go below the end marker.
//! Liberator, Urza's Battlethopter {3}
//! Legendary Artifact Creature — Thopter, 1/2
//!
//! Flash
//! Flying
//! You may cast colorless spells and artifact spells as though they had flash.
//! Whenever you cast a spell, if the amount of mana spent to cast that spell is greater than
//! Liberator's power, put a +1/+1 counter on Liberator.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LiberatorUrzasBattlethopter
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastSpells(Filter::AnyOf(&[
                Filter::Colorless,
                Filter::Types(Types::ARTIFACT),
            ])),
            when: When::AsInstant,
        }),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Any))
            .only_if(&Condition::Compare(
                Amount::Paid(PaidAmount::ManaSpent(Objects::TriggeredOn)),
                Comparison::MoreThan,
                Amount::Power(Objects::This),
            ))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .wordings(&[Wording::of(1).refers(&[
        (0, Reference::That(ReferenceNoun::Spell)),
        (2, Reference::Name),
    ])])
    .card();
