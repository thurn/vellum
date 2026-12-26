// Generated from the card store by `just card header`: notes go below the end marker.
//! Cantivore {1}{W}{W}
//! Creature — Lhurgoyf, */*
//!
//! Vigilance
//! Cantivore's power and toughness are each equal to the number of enchantment cards in all
//! graveyards.
// End of the generated card header.
// Provisional (unread 369356f95899, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Cantivore
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(
            &Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::EachPlayer,
                Filter::Types(Types::ENCHANTMENT),
            )),
            &Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::EachPlayer,
                Filter::Types(Types::ENCHANTMENT),
            )),
        )],
    })])
    .card();
