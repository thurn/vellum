// Generated from the card store by `just card header`: notes go below the end marker.
//! Revenant {4}{B}
//! Creature — Spirit, */*
//!
//! Flying
//! Revenant's power and toughness are each equal to the number of creature cards in your graveyard.
// End of the generated card header.
// Phase draft 00cf468d30fe: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Revenant
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(
            &Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::CREATURE),
            )),
            &Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::CREATURE),
            )),
        )],
    })])
    .card();
