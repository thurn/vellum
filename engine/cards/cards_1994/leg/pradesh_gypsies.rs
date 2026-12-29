// Generated from the card store by `just card header`: notes go below the end marker.
//! Pradesh Gypsies {2}{G}
//! Creature — Human Nomad, 1/1
//!
//! {1}{G}, {T}: Target creature gets -2/-0 until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PradeshGypsies
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{G}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(-2, 0)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
