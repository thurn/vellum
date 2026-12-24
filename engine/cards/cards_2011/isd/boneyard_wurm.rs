// Generated from the card store by `just card header`: notes go below the end marker.
//! Boneyard Wurm {1}{G}
//! Creature — Wurm, */*
//!
//! Boneyard Wurm's power and toughness are each equal to the number of creature cards in your
//! graveyard.
// End of the generated card header.
// Provisional (unread 1b3702055b40, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoneyardWurm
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
