// Generated from the card store by `just card header`: notes go below the end marker.
//! Splinterfright {2}{G}
//! Creature — Elemental, */*
//!
//! Trample
//! Splinterfright's power and toughness are each equal to the number of creature cards in your
//! graveyard.
//! At the beginning of your upkeep, mill two cards. (Put the top two cards of your library into
//! your graveyard.)
// End of the generated card header.
// Provisional (unread 2a8eb2ec21c9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Splinterfright
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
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
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&mill(you(), 2)),
    ])
    .card();
