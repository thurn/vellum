// Generated from the card store by `just card header`: notes go below the end marker.
//! Frog Tongue {G}
//! Enchantment — Aura
//!
//! Enchant creature
//! When this Aura enters, draw a card.
//! Enchanted creature has reach. (It can block creatures with flying.)
// End of the generated card header.
// Phase draft b7114337eb44: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FrogTongue
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&draw(you(), 1)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::REACH)],
        }),
    ])
    .card();
