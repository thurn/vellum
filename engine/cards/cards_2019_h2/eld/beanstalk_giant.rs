// Generated from the card store by `just card header`: notes go below the end marker.
//! Beanstalk Giant {6}{G}
//! Creature — Giant, */*
//!
//! Beanstalk Giant's power and toughness are each equal to the number of lands you control.
//!
//! Fertile Footsteps {2}{G}
//! Sorcery — Adventure
//!
//! Search your library for a basic land card, put it onto the battlefield, then shuffle. (Then
//! exile this card. You may cast the creature later from exile.)
// End of the generated card header.
// Phase draft 65af7318ef39: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::BeanstalkGiant,
    PrintedShape::BeanstalkGiant,
    &[
        Printed::BeanstalkGiant.abilities(&[Ability::static_ability(&LayerSpec {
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
        })]),
        Printed::FertileFootsteps.abilities(&[Ability::spell().effect(&search(
            you(),
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Found::OntoBattlefield,
        ))]),
    ],
);
