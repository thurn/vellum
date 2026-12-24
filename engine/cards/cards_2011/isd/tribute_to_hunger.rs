// Generated from the card store by `just card header`: notes go below the end marker.
//! Tribute to Hunger {2}{B}
//! Instant
//!
//! Target opponent sacrifices a creature of their choice. You gain life equal to that creature's
//! toughness.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TributeToHunger
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            sacrifice_chosen(target_player(), creature(), 1),
            Effect::GainLife {
                player: you(),
                amount: Amount::Toughness(those()),
            },
        ]))])
    .card();
