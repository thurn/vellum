// Generated from the card store by `just card header`: notes go below the end marker.
//! Sacred Armory {2}
//! Artifact
//!
//! {2}: Target creature gets +1/+0 until end of turn.
// End of the generated card header.
// Provisional (unread f317069268fa, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SacredArmory
    .abilities(&[Ability::activated(Cost::mana(mana("{2}")))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))])
    .card();
