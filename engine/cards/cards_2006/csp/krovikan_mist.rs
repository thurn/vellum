// Generated from the card store by `just card header`: notes go below the end marker.
//! Krovikan Mist {1}{U}
//! Creature — Illusion, */*
//!
//! Flying
//! Krovikan Mist's power and toughness are each equal to the number of Illusions on the
//! battlefield.
// End of the generated card header.
// Provisional (unread 95936703627b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KrovikanMist
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(
            &Amount::Count(&permanents(Filter::Subtype(Subtype::Illusion))),
            &Amount::Count(&permanents(Filter::Subtype(Subtype::Illusion))),
        )],
    })])
    .card();
