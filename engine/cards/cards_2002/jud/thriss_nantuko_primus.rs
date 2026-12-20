// Generated from the card store by `just card header`: notes go below the end marker.
//! Thriss, Nantuko Primus {5}{G}{G}
//! Legendary Creature — Insect Druid, 5/5
//!
//! {G}, {T}: Target creature gets +5/+5 until end of turn.
// End of the generated card header.
// Phase draft b92116abfc35: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
