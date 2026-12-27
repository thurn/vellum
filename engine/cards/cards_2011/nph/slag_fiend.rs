// Generated from the card store by `just card header`: notes go below the end marker.
//! Slag Fiend {R}
//! Creature — Phyrexian Construct, */*
//!
//! Slag Fiend's power and toughness are each equal to the number of artifact cards in all
//! graveyards.
// End of the generated card header.
// Provisional (unread 931f2db048ee, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SlagFiend
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(
            &Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::EachPlayer,
                Filter::Types(Types::ARTIFACT),
            )),
            &Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::EachPlayer,
                Filter::Types(Types::ARTIFACT),
            )),
        )],
    })])
    .card();
