// Generated from the card store by `just card header`: notes go below the end marker.
//! Bio-Asset Allocator {3}{B}{B}
//! Artifact Creature — Borg, 3/4
//!
//! Artifact creatures you control have "Whenever this creature attacks, each opponent loses 1 life
//! and you gain 1 life."
// End of the generated card header.
// Provisional (unread 9ddbcc5a4a0c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BioAssetAllocator
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Types(Types::ARTIFACT),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .grants(&[whenever_attacks(&sequence(&[
        lose_life(each_opponent(), 1),
        gain_life(you(), 1),
    ]))])
    .card();
