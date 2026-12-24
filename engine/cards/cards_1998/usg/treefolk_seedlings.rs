// Generated from the card store by `just card header`: notes go below the end marker.
//! Treefolk Seedlings {2}{G}
//! Creature — Treefolk, 2/*
//!
//! Treefolk Seedlings's toughness is equal to the number of Forests you control.
// End of the generated card header.
// Provisional (unread 7181fa6992cf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TreefolkSeedlings
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[toughness_is(&Amount::Count(&permanents(Filter::All(&[
            Filter::Subtype(Subtype::Forest),
            Filter::Whose(&Players::You),
        ]))))],
    })])
    .card();
