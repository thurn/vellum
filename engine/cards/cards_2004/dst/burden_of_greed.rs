// Generated from the card store by `just card header`: notes go below the end marker.
//! Burden of Greed {3}{B}
//! Instant
//!
//! Target player loses 1 life for each tapped artifact they control.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BurdenOfGreed
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&Effect::LoseLife {
            player: target_player(),
            amount: Amount::Count(&permanents_controlled_by(
                &const { target_player() },
                Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Tapped]),
            )),
        })])
    .card();
