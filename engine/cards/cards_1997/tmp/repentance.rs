// Generated from the card store by `just card header`: notes go below the end marker.
//! Repentance {2}{W}
//! Sorcery
//!
//! Target creature deals damage to itself equal to its power.
// End of the generated card header.
// Provisional (unread 53fb033286fd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Repentance
    .abilities(&[Ability::spell()
        .recipient_first()
        .target(&TargetSpec::creature())
        .effect(&damage_from(
            target(),
            &Recipients::Permanents(target()),
            Amount::Power(target()),
        ))])
    .card();
