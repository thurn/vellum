// Generated from the card store by `just card header`: notes go below the end marker.
//! Battle Squadron {3}{R}{R}
//! Creature — Goblin, */*
//!
//! Flying
//! Battle Squadron's power and toughness are each equal to the number of creatures you control.
// End of the generated card header.
// Phase draft 67686cdd9fa3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BattleSquadron
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
        )],
    })])
    .card();
