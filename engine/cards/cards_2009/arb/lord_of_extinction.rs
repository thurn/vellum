// Generated from the card store by `just card header`: notes go below the end marker.
//! Lord of Extinction {3}{B}{G}
//! Creature — Elemental, */*
//!
//! Lord of Extinction's power and toughness are each equal to the number of cards in all
//! graveyards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LordOfExtinction
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(
            &Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::EachPlayer,
                Filter::Any,
            )),
            &Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::EachPlayer,
                Filter::Any,
            )),
        )],
    })])
    .card();
