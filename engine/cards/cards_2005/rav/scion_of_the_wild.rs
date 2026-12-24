// Generated from the card store by `just card header`: notes go below the end marker.
//! Scion of the Wild {1}{G}{G}
//! Creature — Avatar, */*
//!
//! Scion of the Wild's power and toughness are each equal to the number of creatures you control.
// End of the generated card header.
// Provisional (unread 868d70f3b2f3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScionOfTheWild
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
        )],
    })])
    .card();
