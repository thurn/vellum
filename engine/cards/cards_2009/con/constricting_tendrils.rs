// Generated from the card store by `just card header`: notes go below the end marker.
//! Constricting Tendrils {U}
//! Instant
//!
//! Target creature gets -3/-0 until end of turn.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft 4ae613528967: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConstrictingTendrils
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(-3, 0)],
                Duration::EndOfTurn,
            )),
        Ability::cycling(mana("{2}")),
    ])
    .card();
