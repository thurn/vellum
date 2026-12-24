// Generated from the card store by `just card header`: notes go below the end marker.
//! Kabuto Moth {2}{W}
//! Creature — Spirit, 1/2
//!
//! Flying
//! {T}: Target creature gets +1/+2 until end of turn.
// End of the generated card header.
// Provisional (unread b2b86bc34569, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KabutoMoth
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(1, 2)],
            Duration::EndOfTurn,
        ))])
    .card();
