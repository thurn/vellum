// Generated from the card store by `just card header`: notes go below the end marker.
//! Child of Thorns {G}
//! Creature — Spirit, 1/1
//!
//! Sacrifice this creature: Target creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 607b4122623e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChildOfThorns
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))])
    .card();
