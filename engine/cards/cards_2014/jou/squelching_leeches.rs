// Generated from the card store by `just card header`: notes go below the end marker.
//! Squelching Leeches {2}{B}{B}
//! Creature — Leech, */*
//!
//! Squelching Leeches's power and toughness are each equal to the number of Swamps you control.
// End of the generated card header.
// Provisional (unread be51f5d0cb9c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SquelchingLeeches
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Swamp),
                Filter::Whose(&Players::You),
            ]))),
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Swamp),
                Filter::Whose(&Players::You),
            ]))),
        )],
    })])
    .card();
