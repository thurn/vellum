// Generated from the card store by `just card header`: notes go below the end marker.
//! Hermes, Overseer of Elpis {3}{U}
//! Legendary Creature — Elder Wizard, 2/4
//!
//! Whenever you cast a noncreature spell, create a 1/1 blue Bird creature token with flying and
//! vigilance.
//! Whenever you attack with one or more Birds, scry 2.
// End of the generated card header.
// Phase draft 89bc8631c8c7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Hermes, Overseer of Elpis
static BIRD: CardDef = Token::BirdTokenU
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .card();

pub static CARD: CardDef =
    Printed::HermesOverseerOfElpis
        .abilities(&[
            Ability::triggered(&Trigger::casts(Players::You, noncreature()))
                .effect(&create_tokens(you(), &BIRD, 1)),
            Ability::triggered(
                &const {
                    Trigger::attack_with(
                        Players::You,
                        Filter::Subtype(Subtype::Bird),
                        Declared::at_least(1),
                    )
                },
            )
            .effect(&scry(you(), 2)),
        ])
        .card()
        .creating(&[&BIRD]);
