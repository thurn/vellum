// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirkwood Pathmaker {2}{G}
//! Creature — Elf Ranger, */*
//!
//! Mirkwood Pathmaker's power and toughness are each equal to the number of lands you control.
// End of the generated card header.
// Phase draft 920fd57772a0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MirkwoodPathmaker
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ]))),
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ]))),
        )],
    })])
    .card();
