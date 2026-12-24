// Generated from the card store by `just card header`: notes go below the end marker.
//! Fists of the Anvil {1}{R}
//! Instant
//!
//! Target creature gets +4/+0 until end of turn.
// End of the generated card header.
// Provisional (unread a61f1df7c00c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FistsOfTheAnvil
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(4, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
