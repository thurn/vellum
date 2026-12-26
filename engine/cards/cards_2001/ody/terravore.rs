// Generated from the card store by `just card header`: notes go below the end marker.
//! Terravore {1}{G}{G}
//! Creature — Lhurgoyf, */*
//!
//! Trample
//! Terravore's power and toughness are each equal to the number of land cards in all graveyards.
// End of the generated card header.
// Provisional (unread c6b406647513, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Terravore
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(
            &Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::EachPlayer,
                Filter::Types(Types::LAND),
            )),
            &Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::EachPlayer,
                Filter::Types(Types::LAND),
            )),
        )],
    })])
    .card();
