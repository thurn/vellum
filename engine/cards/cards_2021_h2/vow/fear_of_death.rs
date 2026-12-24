// Generated from the card store by `just card header`: notes go below the end marker.
//! Fear of Death {1}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, mill two cards. (Put the top two cards of your library into your
//! graveyard.)
//! Enchanted creature gets -X/-0, where X is the number of cards in your graveyard.
// End of the generated card header.
// Phase draft 7c47d9fac59d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FearOfDeath
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&mill(you(), 2)),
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
