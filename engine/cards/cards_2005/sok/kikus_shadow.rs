// Generated from the card store by `just card header`: notes go below the end marker.
//! Kiku's Shadow {B}{B}
//! Sorcery
//!
//! Target creature deals damage to itself equal to its power.
// End of the generated card header.
// Provisional (unread 5967f1056770, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KikusShadow
    .abilities(&[Ability::spell()
        .recipient_first()
        .target(&TargetSpec::creature())
        .effect(&damage_from(
            target(),
            &Recipients::Permanents(target()),
            Amount::Power(target()),
        ))])
    .card();
