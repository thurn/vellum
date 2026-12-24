// Generated from the card store by `just card header`: notes go below the end marker.
//! Aquus Steed {3}{U}
//! Creature — Beast, 1/3
//!
//! {2}{U}, {T}: Target creature gets -2/-0 until end of turn.
// End of the generated card header.
// Provisional (unread e003d292cb67, rulings, ui): `just set debt` says what is left to settle.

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
