// Generated from the card store by `just card header`: notes go below the end marker.
//! Elven Lyre {2}
//! Artifact
//!
//! {1}, {T}, Sacrifice this artifact: Target creature gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread 94165bd63201, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElvenLyre
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
