// Generated from the card store by `just card header`: notes go below the end marker.
//! Cognivore {6}{U}{U}
//! Creature — Lhurgoyf, */*
//!
//! Flying
//! Cognivore's power and toughness are each equal to the number of instant cards in all graveyards.
// End of the generated card header.
// Provisional (unread 7aaa44795db5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Cognivore
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(
            &Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::EachPlayer,
                Filter::Types(Types::INSTANT),
            )),
            &Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::EachPlayer,
                Filter::Types(Types::INSTANT),
            )),
        )],
    })])
    .card();
