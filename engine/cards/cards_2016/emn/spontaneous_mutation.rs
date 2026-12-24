// Generated from the card store by `just card header`: notes go below the end marker.
//! Spontaneous Mutation {U}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature
//! Enchanted creature gets -X/-0, where X is the number of cards in your graveyard.
// End of the generated card header.
// Phase draft 5559c8915d44: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpontaneousMutation
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&graveyard_of(&Players::You)),
                &Amount::Fixed(0),
                PtSigns::Minus,
            )],
        })
        .where_x(),
    ])
    .card();
