// Generated from the card store by `just card header`: notes go below the end marker.
//! Renewing Dawn {1}{W}
//! Sorcery
//!
//! You gain 2 life for each Mountain target opponent controls.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RenewingDawn
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Times(
                2,
                &Amount::Count(&permanents_controlled_by(
                    &target_player(),
                    Filter::Subtype(Subtype::Mountain),
                )),
            ),
        })])
    .card();
