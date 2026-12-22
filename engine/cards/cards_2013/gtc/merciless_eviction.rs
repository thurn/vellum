// Generated from the card store by `just card header`: notes go below the end marker.
//! Merciless Eviction {4}{W}{B}
//! Sorcery
//!
//! Choose one —
//! • Exile all artifacts.
//! • Exile all creatures.
//! • Exile all enchantments.
//! • Exile all planeswalkers.
// End of the generated card header.
// Phase draft 5ffcb49bcdff: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MercilessEviction
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::ONE,
        repeat: false,
        extra: None,
        modes: &[
            Mode::new(&exile(permanents(Filter::Types(Types::ARTIFACT))), &[]),
            Mode::new(&exile(permanents(Filter::Types(Types::CREATURE))), &[]),
            Mode::new(&exile(permanents(Filter::Types(Types::ENCHANTMENT))), &[]),
            Mode::new(&exile(permanents(Filter::Types(Types::PLANESWALKER))), &[]),
        ],
        spree: false,
    })])
    .card();
