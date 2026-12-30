// Generated from the card store by `just card header`: notes go below the end marker.
//! Shauku, Endbringer {5}{B}{B}
//! Legendary Creature — Vampire, 5/5
//!
//! Flying
//! Shauku can't attack if there's another creature on the battlefield.
//! At the beginning of your upkeep, you lose 3 life.
//! {T}: Exile target creature and put a +1/+1 counter on Shauku.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShaukuEndbringer
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Attack(Objects::This),
            when: When::Never,
        })
        .only_if(&Condition::Compare(
            Amount::Count(&Objects::Other(&permanents(Filter::Types(Types::CREATURE)))),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&lose_life(you(), 3)),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                exile(target()),
                add_counters(this(), CounterKind::PlusOne, 1),
            ])),
    ])
    .wordings(&[
        Wording::of(1).says_you(),
        Wording::of(2).joined(&[Join::And]),
    ])
    .card();
