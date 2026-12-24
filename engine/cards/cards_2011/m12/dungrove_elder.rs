// Generated from the card store by `just card header`: notes go below the end marker.
//! Dungrove Elder {2}{G}
//! Creature — Treefolk, */*
//!
//! Hexproof (This creature can't be the target of spells or abilities your opponents control.)
//! Dungrove Elder's power and toughness are each equal to the number of Forests you control.
// End of the generated card header.
// Provisional (unread 6d0879dc51e8, rulings, ui): `just set debt` says what is left to settle.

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
