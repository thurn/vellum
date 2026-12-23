// Generated from the card store by `just card header`: notes go below the end marker.
//! Dungrove Elder {2}{G}
//! Creature — Treefolk, */*
//!
//! Hexproof (This creature can't be the target of spells or abilities your opponents control.)
//! Dungrove Elder's power and toughness are each equal to the number of Forests you control.
// End of the generated card header.
// Phase draft 6d0879dc51e8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DungroveElder
    .keywords(Keywords::HEXPROOF)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Forest),
                Filter::Whose(&Players::You),
            ]))),
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Forest),
                Filter::Whose(&Players::You),
            ]))),
        )],
    })])
    .card();
