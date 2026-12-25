// Generated from the card store by `just card header`: notes go below the end marker.
//! Serpent of the Endless Sea {4}{U}
//! Creature — Serpent, */*
//!
//! Serpent of the Endless Sea's power and toughness are each equal to the number of Islands you
//! control.
//! This creature can't attack unless defending player controls an Island.
// End of the generated card header.
// Provisional (unread 8fe38868668d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SerpentOfTheEndlessSea
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Island),
                    Filter::Whose(&Players::You),
                ]))),
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Island),
                    Filter::Whose(&Players::You),
                ]))),
            )],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Attack(Objects::This),
            when: When::Never,
        })
        .only_if(&Condition::Not(&Condition::Compare(
            Amount::Count(&permanents_controlled_by(
                &Players::DefendingPlayer,
                Filter::Subtype(Subtype::Island),
            )),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))),
    ])
    .card();
