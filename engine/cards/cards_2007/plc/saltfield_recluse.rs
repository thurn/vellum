// Generated from the card store by `just card header`: notes go below the end marker.
//! Saltfield Recluse {2}{W}
//! Creature — Human Rebel Cleric, 1/2
//!
//! {T}: Target creature gets -2/-0 until end of turn.
// End of the generated card header.
// Provisional (unread bcf942614964, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SaltfieldRecluse
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-2, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
