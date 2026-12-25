// Generated from the card store by `just card header`: notes go below the end marker.
//! Traproot Kami {G}
//! Creature — Spirit, 0/*
//!
//! Defender; reach (This creature can block creatures with flying.)
//! Traproot Kami's toughness is equal to the number of Forests on the battlefield.
// End of the generated card header.
// Provisional (unread 15d9821bb638, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TraprootKami
    .keywords(Keywords::DEFENDER.union(Keywords::REACH))
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[toughness_is(&Amount::Count(&permanents(Filter::Subtype(
            Subtype::Forest,
        ))))],
    })])
    .card();
