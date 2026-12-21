// Generated from the card store by `just card header`: notes go below the end marker.
//! Daring Fiendbonder {3}{B}
//! Creature — Human Warlock, 5/1
//!
//! Haste
//! This creature attacks each combat if able.
//! {1}{B}, Exile this card from your graveyard: Put an indestructible counter on target creature.
//! Activate only as a sorcery.
// End of the generated card header.
// Phase draft c7646ab1558d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DaringFiendbonder
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(Objects::This),
            when: When::AsUsual,
        }),
        Ability::activated(Cost::of(
            mana("{1}{B}"),
            &[CostPart::This(CostAction::Exile)],
        ))
        .as_a_sorcery()
        .in_graveyard()
        .target(&TargetSpec::creature())
        .effect(&add_counters(target(), CounterKind::Indestructible, 1)),
    ])
    .card();
