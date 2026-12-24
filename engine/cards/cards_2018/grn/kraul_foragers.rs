// Generated from the card store by `just card header`: notes go below the end marker.
//! Kraul Foragers {4}{G}
//! Creature — Insect Scout, 4/4
//!
//! Undergrowth — When this creature enters, you gain 1 life for each creature card in your
//! graveyard.
// End of the generated card header.
// Phase draft 20fd8217a38a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KraulForagers
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .undergrowth()
        .effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::CREATURE),
            )),
        })])
    .card();
