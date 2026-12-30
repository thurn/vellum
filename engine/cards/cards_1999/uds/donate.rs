// Generated from the card store by `just card header`: notes go below the end marker.
//! Donate {2}{U}
//! Sorcery
//!
//! Target player gains control of target permanent you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Donate
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::player(),
            TargetSpec::permanent(Filter::Whose(&Players::You)),
        ])
        .effect(&modify(
            nth_target(1),
            &[Modification::ControlBy(&target_player())],
            Duration::Indefinite,
        ))])
    .card();
