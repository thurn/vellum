// Generated from the card store by `just card header`: notes go below the end marker.
//! Darksteel Juggernaut {5}
//! Artifact Creature — Juggernaut, */*
//!
//! Indestructible
//! Darksteel Juggernaut's power and toughness are each equal to the number of artifacts you
//! control.
//! This creature attacks each combat if able.
// End of the generated card header.
// Phase draft 2b2cacc1cac3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarksteelJuggernaut
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                ]))),
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                ]))),
            )],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(Objects::This),
            when: When::AsUsual,
        }),
    ])
    .card();
