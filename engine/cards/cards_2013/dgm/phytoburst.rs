// Generated from the card store by `just card header`: notes go below the end marker.
//! Phytoburst {1}{G}
//! Sorcery
//!
//! Target creature gets +5/+5 until end of turn.
// End of the generated card header.
// Provisional (unread 73f6a3d8f751, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Phytoburst
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(5, 5)],
            Duration::EndOfTurn,
        ))])
    .card();
