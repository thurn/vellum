// Generated from the card store by `just card header`: notes go below the end marker.
//! Pain {B}
//! Sorcery
//!
//! Target player discards a card.
//!
//! Suffering {3}{R}
//! Sorcery
//!
//! Destroy target land.
// End of the generated card header.
// Phase draft e0f0d649f406: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::PainSuffering,
    PrintedShape::Pain,
    &[
        Printed::Pain.abilities(&[Ability::spell()
            .target(&TargetSpec::player())
            .effect(&discard(target_player(), 1))]),
        Printed::Suffering.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::LAND),
            ))
            .effect(&destroy(target()))]),
    ],
);
