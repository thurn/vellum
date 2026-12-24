// Generated from the card store by `just card header`: notes go below the end marker.
//! Gorilla Pack {2}{G}
//! Creature — Ape, 3/3
//!
//! This creature can't attack unless defending player controls a Forest.
//! When you control no Forests, sacrifice this creature.
// End of the generated card header.
// Provisional (unread 82abc9c25bd3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GorillaPack
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Attack {
                attackers: Objects::This,
                unless_defender_controls: Some(Filter::Subtype(Subtype::Forest)),
            },
            when: When::Never,
        }),
        Ability::triggered(&Trigger::state(&Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Forest),
                yours(),
            ]))),
            Comparison::Equal,
            Amount::Fixed(0),
        )))
        .effect(&sacrifice(this())),
    ])
    .card();
