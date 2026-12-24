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
// Provisional (unread e0f0d649f406, rulings, ui): `just set debt` says what is left to settle.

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
