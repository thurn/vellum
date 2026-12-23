// Generated from the card store by `just card header`: notes go below the end marker.
//! Ulvenwald Hydra {4}{G}{G}
//! Creature — Hydra, */*
//!
//! Reach
//! Ulvenwald Hydra's power and toughness are each equal to the number of lands you control.
//! When this creature enters, you may search your library for a land card, put it onto the
//! battlefield tapped, then shuffle.
// End of the generated card header.
// Phase draft 0772fd0e6d59: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UlvenwaldHydra
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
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
        }),
        when_enters(&may(
            you(),
            &search(
                you(),
                Filter::Types(Types::LAND),
                Found::OntoBattlefieldTapped,
            ),
        )),
    ])
    .card();
