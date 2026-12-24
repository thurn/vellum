// Generated from the card store by `just card header`: notes go below the end marker.
//! Tuknir Deathlock {R}{R}{G}{G}
//! Legendary Creature — Human Wizard, 2/2
//!
//! Flying
//! {R}{G}, {T}: Target creature gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread 710b9cbdffe3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TuknirDeathlock
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of(mana("{R}{G}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
