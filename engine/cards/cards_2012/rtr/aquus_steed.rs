// Generated from the card store by `just card header`: notes go below the end marker.
//! Aquus Steed {3}{U}
//! Creature — Beast, 1/3
//!
//! {2}{U}, {T}: Target creature gets -2/-0 until end of turn.
// End of the generated card header.
// Phase draft e003d292cb67: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AquusSteed
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(-2, 0)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
