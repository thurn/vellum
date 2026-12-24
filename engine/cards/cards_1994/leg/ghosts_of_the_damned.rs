// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghosts of the Damned {1}{B}{B}
//! Creature — Spirit, 0/2
//!
//! {T}: Target creature gets -1/-0 until end of turn.
// End of the generated card header.
// Provisional (unread e0fae78d81cb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhostsOfTheDamned
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-1, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
