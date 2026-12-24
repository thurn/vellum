// Generated from the card store by `just card header`: notes go below the end marker.
//! Beast of Burden {6}
//! Artifact Creature — Golem, */*
//!
//! Beast of Burden's power and toughness are each equal to the number of creatures on the
//! battlefield.
// End of the generated card header.
// Provisional (unread 87b7dca85ff6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BeastOfBurden
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(
            &Amount::Count(&permanents(Filter::Types(Types::CREATURE))),
            &Amount::Count(&permanents(Filter::Types(Types::CREATURE))),
        )],
    })])
    .card();
