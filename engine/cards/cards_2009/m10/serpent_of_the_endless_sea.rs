// Generated from the card store by `just card header`: notes go below the end marker.
//! Serpent of the Endless Sea {4}{U}
//! Creature — Serpent, */*
//!
//! Serpent of the Endless Sea's power and toughness are each equal to the number of Islands you
//! control.
//! This creature can't attack unless defending player controls an Island.
// End of the generated card header.
// Provisional (unread 48e4ec2c76d9, proof, rulings, ui): `just set debt` says what is left to settle.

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
            what: Governed::Attack {
                attackers: Objects::This,
                unless_defender_controls: Some(Filter::Subtype(Subtype::Island)),
            },
            when: When::Never,
        }),
    ])
    .card();
