// Generated from the card store by `just card header`: notes go below the end marker.
//! Nezumi Bone-Reader {1}{B}
//! Creature — Rat Shaman, 1/1
//!
//! {B}, Sacrifice a creature: Target player discards a card. Activate only as a sorcery.
// End of the generated card header.
// Phase draft 5b4a6b41852d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NezumiBoneReader
    .abilities(&[Ability::activated(Cost::of(
        mana("{B}"),
        &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
    ))
    .as_a_sorcery()
    .target(&TargetSpec::player())
    .effect(&discard(target_player(), 1))])
    .card();
