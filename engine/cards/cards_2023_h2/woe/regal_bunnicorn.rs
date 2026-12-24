// Generated from the card store by `just card header`: notes go below the end marker.
//! Regal Bunnicorn {1}{W}
//! Creature — Rabbit Unicorn, */*
//!
//! Regal Bunnicorn's power and toughness are each equal to the number of nonland permanents you
//! control.
// End of the generated card header.
// Provisional (unread f23840146b8c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RegalBunnicorn
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Not(&Filter::Types(Types::LAND)),
                Filter::Whose(&Players::You),
            ]))),
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Not(&Filter::Types(Types::LAND)),
                Filter::Whose(&Players::You),
            ]))),
        )],
    })])
    .card();
