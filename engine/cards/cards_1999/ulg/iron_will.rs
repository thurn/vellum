// Generated from the card store by `just card header`: notes go below the end marker.
//! Iron Will {W}
//! Instant
//!
//! Target creature gets +0/+4 until end of turn.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft bc73680354af: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IronWill
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(0, 4)],
                Duration::EndOfTurn,
            )),
        Ability::cycling(mana("{2}")),
    ])
    .card();
