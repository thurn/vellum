// Generated from the card store by `just card header`: notes go below the end marker.
//! Magnivore {2}{R}{R}
//! Creature — Lhurgoyf, */*
//!
//! Haste (This creature can attack and {T} as soon as it comes under your control.)
//! Magnivore's power and toughness are each equal to the number of sorcery cards in all graveyards.
// End of the generated card header.
// Provisional (unread c1a99c3e11f5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Magnivore
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(
            &Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::EachPlayer,
                Filter::Types(Types::SORCERY),
            )),
            &Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::EachPlayer,
                Filter::Types(Types::SORCERY),
            )),
        )],
    })])
    .card();
