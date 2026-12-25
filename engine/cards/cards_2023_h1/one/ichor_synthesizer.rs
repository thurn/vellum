// Generated from the card store by `just card header`: notes go below the end marker.
//! Ichor Synthesizer {1}{U}
//! Creature — Phyrexian Wizard, 1/3
//!
//! Whenever you cast a noncreature spell, put an oil counter on this creature.
//! As long as this creature has four or more oil counters on it, it gets +2/+0 and can't be
//! blocked.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IchorSynthesizer
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).effect(&add_counters(
            this(),
            CounterKind::Oil,
            1,
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Counters(Objects::This, CounterKind::Oil),
                Comparison::AtLeast,
                Amount::Fixed(4),
            )),
            modifications: &[Modification::ModifyPt(2, 0)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::This),
            when: When::AsUsual,
        })
        .only_if(&Condition::Compare(
            Amount::Counters(Objects::This, CounterKind::Oil),
            Comparison::AtLeast,
            Amount::Fixed(4),
        ))
        .in_paragraph_before(),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
