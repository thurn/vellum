// Generated from the card store by `just card header`: notes go below the end marker.
//! Nantuko Disciple {3}{G}
//! Creature — Insect Druid, 2/2
//!
//! {G}, {T}: Target creature gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread eca787052da1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NantukoDisciple
    .abilities(
        &[Ability::activated(Cost::of(mana("{G}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ))],
    )
    .card();
