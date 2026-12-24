// Generated from the card store by `just card header`: notes go below the end marker.
//! Kraul Foragers {4}{G}
//! Creature — Insect Scout, 4/4
//!
//! Undergrowth — When this creature enters, you gain 1 life for each creature card in your
//! graveyard.
// End of the generated card header.
// Provisional (unread 20fd8217a38a, rulings, ui): `just set debt` says what is left to settle.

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
