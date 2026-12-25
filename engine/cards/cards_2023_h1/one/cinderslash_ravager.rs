// Generated from the card store by `just card header`: notes go below the end marker.
//! Cinderslash Ravager {4}{R}{G}
//! Creature — Phyrexian Warrior, 5/5
//!
//! This spell costs {1} less to cast for each permanent you control with oil counters on it.
//! Vigilance
//! When this creature enters, it deals 1 damage to each creature your opponents control.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CinderslashRavager
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessBy(&Amount::Count(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                with_counter(CounterKind::Oil),
            ])))),
        ))
        .on_the_stack(),
        when_enters(&Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]))),
            amount: Amount::Fixed(1),
        }),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).refers(&[(1, Reference::It)]),
    ])
    .card();
