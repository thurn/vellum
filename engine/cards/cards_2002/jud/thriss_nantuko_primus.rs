// Generated from the card store by `just card header`: notes go below the end marker.
//! Thriss, Nantuko Primus {5}{G}{G}
//! Legendary Creature — Insect Druid, 5/5
//!
//! {G}, {T}: Target creature gets +5/+5 until end of turn.
// End of the generated card header.
// Provisional (unread b92116abfc35, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThrissNantukoPrimus
    .abilities(
        &[Ability::activated(Cost::of(mana("{G}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(5, 5)],
                Duration::EndOfTurn,
            ))],
    )
    .card();
