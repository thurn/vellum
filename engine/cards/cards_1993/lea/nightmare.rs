// Generated from the card store by `just card header`: notes go below the end marker.
//! Nightmare {5}{B}
//! Creature — Nightmare Horse, */*
//!
//! Flying (This creature can't be blocked except by creatures with flying or reach.)
//! Nightmare's power and toughness are each equal to the number of Swamps you control.
// End of the generated card header.
// Provisional (unread d56aedb26a72, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Nightmare
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Swamp),
                Filter::Whose(&Players::You),
            ]))),
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Swamp),
                Filter::Whose(&Players::You),
            ]))),
        )],
    })])
    .card();
